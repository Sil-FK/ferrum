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
pub const SHIM_VERSION: &str = "v10-native-msg-capture-firefox-2026-12";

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
    },
    RemoveTabs {
        tab_ids: Vec<u64>,
    },
    ExecuteScript {
        tab_id: Option<u64>,
        code: String,
    },
    InsertCss {
        tab_id: Option<u64>,
        css: String,
    },
    SendMessageToTab {
        tab_id: Option<u64>,
        message: Value,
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
    pub token: String,
    tabs: Arc<RwLock<Vec<BridgeTab>>>,
    events: Arc<RwLock<Vec<BridgeTabEvent>>>,
    event_seq: Arc<AtomicU64>,
    event_notify: Arc<(Mutex<u64>, Condvar)>,
    pub badges: Arc<RwLock<HashMap<String, BadgeState>>>,
    pub tab_badges: Arc<RwLock<HashMap<(String, u64), BadgeState>>>,
    pub dnr_badge_exts: Arc<RwLock<HashSet<String>>>,
}

impl ExtBridge {
    fn load_or_create_token() -> String {
        let path = crate::config::data_dir().join(".ext_bridge_token");
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let trimmed = raw.trim();
            if trimmed.len() >= 16 {
                return trimmed.to_string();
            }
        }
        let tok = Uuid::new_v4().simple().to_string();
        let _ = std::fs::write(&path, &tok);
        tok
    }

    pub fn start<F>(on_cmd: F) -> Self
    where
        F: Fn(ExtBridgeCmd) + Send + Sync + 'static,
    {
        // Prefer deterministic local port 47891 so Chromium's cached MV3 Service Worker ScriptCache
        // always reaches the live bridge immediately across restarts; fall back to any free port!
        let listener = (47891u16..47910u16)
            .find_map(|p| TcpListener::bind(("127.0.0.1", p)).ok())
            .or_else(|| TcpListener::bind("127.0.0.1:0").ok())
            .expect("Impossible d'ouvrir le pont local extensions");
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let token = Self::load_or_create_token();

        let tabs = Arc::new(RwLock::new(Vec::<BridgeTab>::new()));
        let events = Arc::new(RwLock::new(Vec::<BridgeTabEvent>::new()));
        let event_seq = Arc::new(AtomicU64::new(0));
        let event_notify = Arc::new((Mutex::new(0u64), Condvar::new()));
        let badges = Arc::new(RwLock::new(HashMap::<String, BadgeState>::new()));
        let tab_badges = Arc::new(RwLock::new(HashMap::<(String, u64), BadgeState>::new()));
        let dnr_badge_exts = Arc::new(RwLock::new(HashSet::<String>::new()));

        let tabs_srv = Arc::clone(&tabs);
        let events_srv = Arc::clone(&events);
        let notify_srv = Arc::clone(&event_notify);
        let badges_srv = Arc::clone(&badges);
        let tab_badges_srv = Arc::clone(&tab_badges);
        let dnr_srv = Arc::clone(&dnr_badge_exts);
        let token_srv = token.clone();
        let cb = Arc::new(on_cmd);

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
                let t = Arc::clone(&tabs_srv);
                let ev = Arc::clone(&events_srv);
                let nf = Arc::clone(&notify_srv);
                let bg = Arc::clone(&badges_srv);
                let tbg = Arc::clone(&tab_badges_srv);
                let dnr = Arc::clone(&dnr_srv);
                let tok = token_srv.clone();
                let cb_c = Arc::clone(&cb);
                std::thread::spawn(move || {
                    handle_http_conn(stream, &tok, &t, &ev, &nf, &bg, &tbg, &dnr, &*cb_c);
                });
            }
        });

        Self {
            port,
            token,
            tabs,
            events,
            event_seq,
            event_notify,
            badges,
            tab_badges,
            dnr_badge_exts,
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Dispatches a real `chrome.action.onClicked(tab)` event to a specific extension (e.g. Widilo!)
    /// and immediately wakes any long-polling extension worker in < 0.1 ms!
    pub fn trigger_action_click(&self, ext_id: &str, tab: BridgeTab) {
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

    /// Generates the self-contained `__ferrum_chrome_shim.js` injected into both MV3 Service Workers
    /// and Extension Popups/Options pages so `chrome.tabs`, `chrome.scripting`, `chrome.alarms`,
    /// `chrome.windows`, and `chrome.action` work seamlessly in Ferrum!
    pub fn build_shim_js(&self, ferrum_ext_id: &str, is_firefox: bool) -> String {
        let base_json = serde_json::to_string(&self.base_url()).unwrap_or_else(|_| "\"\"".into());
        let token_json = serde_json::to_string(&self.token).unwrap_or_else(|_| "\"\"".into());
        let ext_json = serde_json::to_string(ferrum_ext_id).unwrap_or_else(|_| "\"\"".into());
        let ff_flag = if is_firefox { "true" } else { "false" };

        format!(
            r##"/* Ferrum Native Chrome Extension API Bridge (tabs, scripting, alarms, windows, action) */
(function(G) {{
  if (G.__FERRUM_EXT_BRIDGE_READY__) return;
  G.__FERRUM_EXT_BRIDGE_READY__ = true;

  let activeBase = {base};
  const TOKEN = {token};
  const FERRUM_EXT_ID = {ext_id};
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
            body: JSON.stringify({{ token: TOKEN, ext_id: FERRUM_EXT_ID, method: 'events.head', params: {{}} }})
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
    const body = JSON.stringify({{ token: TOKEN, ext_id: FERRUM_EXT_ID, method, params: params || {{}} }});
    const opts = {{
      method: 'POST',
      headers: {{ 'Content-Type': 'application/json', 'X-Ferrum-Token': TOKEN }},
      body
    }};
    try {{
      const r = await fetch(activeBase + '/rpc', opts);
      const d = await r.json();
      return (d && Object.prototype.hasOwnProperty.call(d, 'result')) ? d.result : d;
    }} catch(_) {{
      try {{
        const live = await probeLiveBase();
        if (live) {{
          const r2 = await fetch(live + '/rpc', opts);
          const d2 = await r2.json();
          return (d2 && Object.prototype.hasOwnProperty.call(d2, 'result')) ? d2.result : d2;
        }}
      }} catch(_) {{}}
      return null;
    }}
  }}

  function wrapAsync(promise, cb) {{
    if (typeof cb === 'function') {{
      promise.then(res => {{ try {{ cb(res); }} catch(_) {{}} }}).catch(() => {{ try {{ cb(undefined); }} catch(_) {{}} }});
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

  // Track bidirectional mapping between Chromium WebView2 native tab IDs (seen in content-script sender.tab.id)
  // and Ferrum tab IDs/URLs so tabs.sendMessage, tabs.connect, action.onClicked & badges work 100% natively!
  const nativeTabIdByUrl = new Map();
  const ferrumTabIdByNative = new Map();
  const nativeTabIdByFerrum = new Map();
  let lastSeenNativeTabId = null;

  function recordSenderTab(sender) {{
    try {{
      if (sender && sender.tab && typeof sender.tab.id === 'number' && sender.tab.id > 0) {{
        lastSeenNativeTabId = sender.tab.id;
        if (sender.tab.url) {{
          nativeTabIdByUrl.set(sender.tab.url, sender.tab.id);
        }}
      }}
    }} catch(_) {{}}
  }}

  function toFerrumTabId(tid) {{
    if (tid == null) return null;
    const n = Number(tid);
    return ferrumTabIdByNative.has(n) ? ferrumTabIdByNative.get(n) : n;
  }}

  function toNativeTabId(tid) {{
    if (tid == null) return lastSeenNativeTabId;
    const n = Number(tid);
    if (ferrumTabIdByNative.has(n)) return n;
    if (nativeTabIdByFerrum.has(n)) return nativeTabIdByFerrum.get(n);
    return lastSeenNativeTabId != null ? lastSeenNativeTabId : n;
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
        for (const t of arr) {{
          if (t && t.url && nativeTabIdByUrl.has(t.url)) {{
            const nid = nativeTabIdByUrl.get(t.url);
            ferrumTabIdByNative.set(nid, t.id);
            nativeTabIdByFerrum.set(t.id, nid);
          }}
        }}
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
      return wrapAsync(rpc('tabs.remove', {{ tabIds: ids }}), cb);
    }},
    sendMessage(tabId, message, options, cb) {{
      if (typeof options === 'function') {{ cb = options; options = undefined; }}
      const nativeId = toNativeTabId(tabId);
      const p = (async () => {{
        // Try Chromium's native content-script message channel FIRST so extensions like Chrome Capture,
        // iGraal, uBlock Element Picker & Dark Reader receive real responses from their isolated world!
        if (rawChrome.tabs && typeof rawChrome.tabs.sendMessage === 'function' && nativeId != null) {{
          try {{
            const nativeRes = await new Promise((resolve, reject) => {{
              try {{
                const done = (r) => {{
                  if (rawChrome.runtime && rawChrome.runtime.lastError) reject(rawChrome.runtime.lastError);
                  else resolve(r);
                }};
                if (options !== undefined) rawChrome.tabs.sendMessage(nativeId, message, options, done);
                else rawChrome.tabs.sendMessage(nativeId, message, done);
              }} catch(err) {{ reject(err); }}
            }});
            return nativeRes;
          }} catch(_) {{}}
        }}
        return rpc('tabs.sendMessage', {{ tabId: toFerrumTabId(tabId), message }});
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
      return {{
        name: (connectInfo && connectInfo.name) || '',
        onMessage: makeEvent(),
        onDisconnect: makeEvent(),
        postMessage(msg) {{ rpc('tabs.sendMessage', {{ tabId: toFerrumTabId(tabId), message: msg }}); }},
        disconnect() {{}}
      }};
    }},
    captureVisibleTab(winId, opts, cb) {{
      if (typeof winId === 'function') {{ cb = winId; opts = {{}}; }}
      else if (typeof winId === 'object' && winId !== null) {{ cb = opts; opts = winId; }}
      else if (typeof opts === 'function') {{ cb = opts; opts = {{}}; }}
      const fmt = (opts && opts.format === 'jpeg') ? 'jpeg' : 'png';
      return wrapAsync(rpc('tabs.captureVisibleTab', {{ format: fmt }}).then(u => (typeof u === 'string' ? u : '')), cb);
    }},
    MAX_CAPTURE_VISIBLE_TAB_CALLS_PER_SECOND: 2,
    goBack(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return wrapAsync(Promise.resolve(), cb); }},
    goForward(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return wrapAsync(Promise.resolve(), cb); }},
    duplicate(tabId, cb) {{ return wrapAsync(rpc('tabs.get', {{ tabId: toFerrumTabId(tabId) }}), cb); }},
    move(tabIds, _props, cb) {{ return wrapAsync(Promise.resolve(Array.isArray(tabIds) ? [] : null), cb); }},
    discard(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return wrapAsync(Promise.resolve(null), cb); }},
    highlight(_info, cb) {{ return wrapAsync(rpc('windows.get', {{ windowId: 1 }}), cb); }},
    detectLanguage(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return wrapAsync(Promise.resolve('fr'), cb); }},
    getZoom(_tabId, cb) {{ if (typeof _tabId === 'function') cb = _tabId; return wrapAsync(Promise.resolve(1), cb); }},
    setZoom(_tabId, _factor, cb) {{ if (typeof _factor === 'function') cb = _factor; return wrapAsync(Promise.resolve(), cb); }},
    group(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return wrapAsync(Promise.resolve(1), cb); }},
    ungroup(_tabIds, cb) {{ if (typeof _tabIds === 'function') cb = _tabIds; return wrapAsync(Promise.resolve(), cb); }},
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
              const tab = {{ ...ev.tab }};
              if (tab.url && nativeTabIdByUrl.has(tab.url)) {{
                const nid = nativeTabIdByUrl.get(tab.url);
                ferrumTabIdByNative.set(nid, tab.id);
                tab.id = nid;
              }} else if (lastSeenNativeTabId != null) {{
                ferrumTabIdByNative.set(lastSeenNativeTabId, tab.id);
                tab.id = lastSeenNativeTabId;
              }}
              onActionClicked._emit(tab);
            }} else if (ev.kind === 'updated' && ev.tab) {{
              onUpdated._emit(ev.tab_id, ev.change_info || {{}}, ev.tab);
            }} else if (ev.kind === 'removed') {{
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

  // ---------- 2. chrome.scripting (Native registerContentScripts + full files/func/code executeScript!) ----------
  async function loadExtFiles(files) {{
    const chunks = [];
    for (const f of files) {{
      try {{
        const clean = String(f || '').replace(/^\/+/, '');
        const u = (rawChrome.runtime && typeof rawChrome.runtime.getURL === 'function')
          ? rawChrome.runtime.getURL(clean)
          : ('/' + clean);
        const res = await fetch(u);
        if (res && res.ok) chunks.push(await res.text());
      }} catch(_) {{}}
    }}
    return chunks.join('\n');
  }}

  const scriptingOverrides = {{
    executeScript(injection, cb) {{
      const target = (injection && injection.target) || {{}};
      const rawTid = target.tabId != null ? Number(target.tabId) : null;
      const tabId = toFerrumTabId(rawTid);

      const runBridge = async () => {{
        let code = '';
        if (injection && Array.isArray(injection.files) && injection.files.length) {{
          code = await loadExtFiles(injection.files);
        }} else if (injection && typeof injection.func === 'function') {{
          const argsJson = JSON.stringify(Array.isArray(injection.args) ? injection.args : []);
          code = '(' + injection.func.toString() + ').apply(null, ' + argsJson + ');';
        }} else if (injection && typeof injection.code === 'string') {{
          code = injection.code;
        }}
        if (code) {{
          await rpc('scripting.executeScript', {{ tabId, code }});
        }}
        return [{{ frameId: 0, result: null }}];
      }};

      // If WebView2 has native chrome.scripting.executeScript AND we have a real native tabId, try it first!
      const p = (async () => {{
        if (rawChrome.scripting && typeof rawChrome.scripting.executeScript === 'function' && rawTid != null && (ferrumTabIdByNative.has(rawTid) || rawTid === lastSeenNativeTabId)) {{
          try {{
            const nativeRes = await new Promise((resolve, reject) => {{
              try {{
                rawChrome.scripting.executeScript(injection, (r) => {{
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
        if (css) await rpc('scripting.insertCSS', {{ tabId, css }});
      }})();
      return wrapAsync(p, cb);
    }}
  }};

  const scriptingFallback = {{
    removeCSS(_injection, cb) {{ if (typeof _injection === 'function') cb = _injection; return wrapAsync(Promise.resolve(), cb); }},
    registerContentScripts(_s, cb) {{ if (typeof _s === 'function') cb = _s; return wrapAsync(Promise.resolve(), cb); }},
    unregisterContentScripts(f, cb) {{ if (typeof f === 'function') cb = f; return wrapAsync(Promise.resolve(), cb); }},
    getRegisteredContentScripts(f, cb) {{ if (typeof f === 'function') cb = f; return wrapAsync(Promise.resolve([]), cb); }},
    updateContentScripts(_s, cb) {{ if (typeof _s === 'function') cb = _s; return wrapAsync(Promise.resolve(), cb); }}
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
      const u = (createData && typeof createData.url === 'string') ? createData.url : (Array.isArray(createData && createData.url) ? createData.url[0] : '');
      if (u) rpc('tabs.create', {{ url: u, active: true }});
      return wrapAsync(rpc('windows.get', {{ windowId: 1 }}), cb);
    }},
    remove(_windowId, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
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

  const alarmsApi = {{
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

  // ---------- 6. chrome.permissions (UNCONDITIONAL auto-grant — WebView2 has no Chrome permission modal!) ----------
  const permOnAdded = makeEvent();
  const permOnRemoved = makeEvent();
  const permissionsApi = {{
    contains(_p, cb) {{ return wrapAsync(Promise.resolve(true), cb); }},
    request(perms, cb) {{
      setTimeout(() => permOnAdded._emit(perms || {{}}), 10);
      return wrapAsync(Promise.resolve(true), cb);
    }},
    remove(_p, cb) {{ return wrapAsync(Promise.resolve(true), cb); }},
    getAll(cb) {{
      return wrapAsync(Promise.resolve({{
        permissions: ['tabs', 'scripting', 'storage', 'unlimitedStorage', 'alarms', 'activeTab', 'notifications', 'contextMenus', 'webNavigation'],
        origins: ['http://*/*', 'https://*/*', '<all_urls>']
      }}), cb);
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
    create(id, _opts, cb) {{ if (typeof id === 'object') {{ cb = _opts; id = 'n_' + Date.now(); }} return wrapAsync(Promise.resolve(String(id || '')), cb); }},
    clear(_id, cb) {{ if (typeof _id === 'function') cb = _id; return wrapAsync(Promise.resolve(true), cb); }},
    getAll(cb) {{ return wrapAsync(Promise.resolve({{}}), cb); }},
    onClicked: makeEvent(), onClosed: makeEvent(), onButtonClicked: makeEvent()
  }});
  const contextMenusApi = mergeNative(rawChrome.contextMenus, {{
    ACTION_MENU_TOP_LEVEL_LIMIT: 6,
    create(_p, cb) {{ if (typeof cb === 'function') cb(); return 'cm'; }},
    update(_i, _p, cb) {{ if (typeof cb === 'function') cb(); }},
    remove(_i, cb) {{ if (typeof cb === 'function') cb(); }},
    removeAll(cb) {{ if (typeof cb === 'function') cb(); }},
    onClicked: makeEvent()
  }});
  const commandsApi = mergeNative(rawChrome.commands, {{ getAll(cb) {{ return wrapAsync(Promise.resolve([]), cb); }}, onCommand: makeEvent() }});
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
    hasDocument(cb) {{ return wrapAsync(Promise.resolve(false), cb); }},
    createDocument(_p, cb) {{ if (typeof _p === 'function') cb = _p; return wrapAsync(Promise.resolve(), cb); }},
    closeDocument(cb) {{ return wrapAsync(Promise.resolve(), cb); }}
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
    handlerBehaviorChanged(cb) {{ return wrapAsync(Promise.resolve(), cb); }}
  }});
  const managementApi = mergeNative(rawChrome.management, {{
    getSelf(cb) {{
      const mf = (rawChrome.runtime && typeof rawChrome.runtime.getManifest === 'function') ? (rawChrome.runtime.getManifest() || {{}}) : {{}};
      const info = {{
        id: (rawChrome.runtime && rawChrome.runtime.id) || FERRUM_EXT_ID,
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
    getAll(cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    get(id, cb) {{ if (typeof id === 'function') cb = id; return wrapAsync(Promise.resolve(null), cb); }},
    setEnabled(_id, _en, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    uninstallSelf(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return wrapAsync(Promise.resolve(), cb); }},
    getPermissionWarningsById(_id, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    onInstalled: makeEvent(), onUninstalled: makeEvent(), onEnabled: makeEvent(), onDisabled: makeEvent()
  }});
  const idleApi = mergeNative(rawChrome.idle, {{
    queryState(_secs, cb) {{ if (typeof _secs === 'function') cb = _secs; return wrapAsync(Promise.resolve('active'), cb); }},
    setDetectionInterval(_secs) {{}},
    getAutoLockDelay(cb) {{ return wrapAsync(Promise.resolve(0), cb); }},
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
          rpc('action.setDnrBadgeMode', {{ enabled: show }});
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
      getEnabledRulesets(cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
      updateEnabledRulesets(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }},
      getDynamicRules(_f, cb) {{ if (typeof _f === 'function') cb = _f; return wrapAsync(Promise.resolve([]), cb); }},
      updateDynamicRules(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }},
      getSessionRules(_f, cb) {{ if (typeof _f === 'function') cb = _f; return wrapAsync(Promise.resolve([]), cb); }},
      updateSessionRules(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }},
      getAvailableStaticRuleCount(cb) {{ return wrapAsync(Promise.resolve(30000), cb); }},
      isRegexSupported(_r, cb) {{ return wrapAsync(Promise.resolve({{ isSupported: true }}), cb); }}
    }}
  );
  const sidePanelApi = mergeNative(rawChrome.sidePanel, {{
    setOptions(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }},
    setPanelBehavior(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }},
    open(_o, cb) {{ if (typeof _o === 'function') cb = _o; return wrapAsync(Promise.resolve(), cb); }}
  }});
  function makeSettingStub(defaultVal) {{
    let currentVal = defaultVal;
    let levelOfControl = 'controllable_by_this_extension';
    const onChange = makeEvent();
    return {{
      get(_d, cb) {{
        if (typeof _d === 'function') cb = _d;
        return wrapAsync(Promise.resolve({{ value: currentVal, levelOfControl }}), cb);
      }},
      set(details, cb) {{
        if (typeof details === 'function') {{ cb = details; details = {{}}; }}
        if (details && Object.prototype.hasOwnProperty.call(details, 'value')) {{
          currentVal = details.value;
          levelOfControl = 'controlled_by_this_extension';
          onChange._emit({{ value: currentVal, levelOfControl }});
        }}
        return wrapAsync(Promise.resolve(), cb);
      }},
      clear(_d, cb) {{
        if (typeof _d === 'function') cb = _d;
        currentVal = defaultVal;
        levelOfControl = 'controllable_by_this_extension';
        onChange._emit({{ value: currentVal, levelOfControl }});
        return wrapAsync(Promise.resolve(), cb);
      }},
      onChange
    }};
  }}
  const proxyApi = mergeNative(rawChrome.proxy, {{
    settings: makeSettingStub({{ mode: 'system' }}),
    onProxyError: makeEvent()
  }});
  const privacyApi = mergeNative(rawChrome.privacy, {{
    network: {{
      networkPredictionEnabled: makeSettingStub(true),
      webRTCIPHandlingPolicy: makeSettingStub('default')
    }},
    services: {{
      autofillEnabled: makeSettingStub(true),
      passwordSavingEnabled: makeSettingStub(true),
      safeBrowsingEnabled: makeSettingStub(true)
    }},
    websites: {{
      thirdPartyCookiesAllowed: makeSettingStub(true),
      hyperlinkAuditingEnabled: makeSettingStub(true),
      referrersEnabled: makeSettingStub(true),
      doNotTrackEnabled: makeSettingStub(false)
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

  const rootBookmarks = [{{
    id: '0',
    title: '',
    children: [
      {{ id: '1', parentId: '0', index: 0, title: 'Barre de favoris', children: [] }},
      {{ id: '2', parentId: '0', index: 1, title: 'Autres favoris', children: [] }}
    ]
  }}];
  const bookmarksApi = mergeNative(rawChrome.bookmarks, {{
    get(_ids, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getChildren(_id, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getRecent(_n, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getTree(cb) {{ return wrapAsync(Promise.resolve(rootBookmarks), cb); }},
    getSubTree(_id, cb) {{ return wrapAsync(Promise.resolve(rootBookmarks), cb); }},
    search(_q, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    create(bm, cb) {{ return wrapAsync(Promise.resolve({{ id: String(Date.now()), parentId: (bm && bm.parentId) || '1', title: (bm && bm.title) || '', url: bm && bm.url }}), cb); }},
    move(id, _dest, cb) {{ return wrapAsync(Promise.resolve({{ id: String(id), title: '' }}), cb); }},
    update(id, changes, cb) {{ return wrapAsync(Promise.resolve({{ id: String(id), ...(changes || {{}}) }}), cb); }},
    remove(_id, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    removeTree(_id, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    onCreated: makeEvent(),
    onRemoved: makeEvent(),
    onChanged: makeEvent(),
    onMoved: makeEvent(),
    onChildrenReordered: makeEvent(),
    onImportBegan: makeEvent(),
    onImportEnded: makeEvent()
  }});

  const dcRules = [];
  const declarativeContentApi = mergeNative(rawChrome.declarativeContent, {{
    PageStateMatcher: function PageStateMatcher(opts) {{ Object.assign(this, opts || {{}}); }},
    ShowAction: function ShowAction() {{}},
    ShowPageAction: function ShowPageAction() {{}},
    SetIcon: function SetIcon(opts) {{ Object.assign(this, opts || {{}}); }},
    RequestContentScript: function RequestContentScript(opts) {{ Object.assign(this, opts || {{}}); }},
    onPageChanged: {{
      addRules(rules, cb) {{ if (Array.isArray(rules)) dcRules.push(...rules); return wrapAsync(Promise.resolve(rules || []), cb); }},
      removeRules(_ids, cb) {{ if (typeof _ids === 'function') cb = _ids; dcRules.length = 0; return wrapAsync(Promise.resolve(), cb); }},
      getRules(_ids, cb) {{ if (typeof _ids === 'function') cb = _ids; return wrapAsync(Promise.resolve([...dcRules]), cb); }}
    }}
  }});

  const identityApi = mergeNative(rawChrome.identity, {{
    getAuthToken(_details, cb) {{ if (typeof _details === 'function') cb = _details; return wrapAsync(Promise.resolve(undefined), cb); }},
    getProfileUserInfo(_details, cb) {{ if (typeof _details === 'function') cb = _details; return wrapAsync(Promise.resolve({{ email: '', id: '' }}), cb); }},
    removeCachedAuthToken(_details, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    clearAllCachedAuthTokens(cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    launchWebAuthFlow(_details, cb) {{ return wrapAsync(Promise.resolve(''), cb); }},
    getRedirectURL(path) {{
      const eid = (rawChrome.runtime && rawChrome.runtime.id) || FERRUM_EXT_ID;
      return 'https://' + eid + '.chromiumapp.org/' + String(path || '').replace(/^\/+/, '');
    }},
    onSignInChanged: makeEvent()
  }});

  const cookiesApi = mergeNative(rawChrome.cookies, {{
    get(_details, cb) {{ return wrapAsync(Promise.resolve(null), cb); }},
    getAll(_details, cb) {{ if (typeof _details === 'function') cb = _details; return wrapAsync(Promise.resolve([]), cb); }},
    set(_details, cb) {{ return wrapAsync(Promise.resolve(null), cb); }},
    remove(_details, cb) {{ return wrapAsync(Promise.resolve(null), cb); }},
    getAllCookieStores(cb) {{ return wrapAsync(Promise.resolve([{{ id: '0', tabIds: [] }}]), cb); }},
    onChanged: makeEvent()
  }});

  const tabCaptureApi = mergeNative(rawChrome.tabCapture, {{
    capture(_opts, cb) {{ return wrapAsync(Promise.resolve(null), cb); }},
    getCapturedTabs(cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getMediaStreamId(_opts, cb) {{ if (typeof _opts === 'function') cb = _opts; return wrapAsync(Promise.resolve(''), cb); }},
    onStatusChanged: makeEvent()
  }});

  const desktopCaptureApi = mergeNative(rawChrome.desktopCapture, {{
    chooseDesktopMedia(_sources, _tab, cb) {{ if (typeof _tab === 'function') cb = _tab; if (typeof cb === 'function') setTimeout(() => cb(''), 0); return 1; }},
    cancelChooseDesktopMedia(_id) {{}}
  }});

  const tabGroupsApi = mergeNative(rawChrome.tabGroups, {{
    TAB_GROUP_ID_NONE: -1,
    get(id, cb) {{ return wrapAsync(Promise.resolve({{ id, collapsed: false, color: 'grey', title: '', windowId: 1 }}), cb); }},
    query(_q, cb) {{ if (typeof _q === 'function') cb = _q; return wrapAsync(Promise.resolve([]), cb); }},
    update(id, props, cb) {{ return wrapAsync(Promise.resolve({{ id, ...(props || {{}}) }}), cb); }},
    move(id, _props, cb) {{ return wrapAsync(Promise.resolve({{ id }}), cb); }},
    onCreated: makeEvent(),
    onUpdated: makeEvent(),
    onRemoved: makeEvent(),
    onMoved: makeEvent()
  }});

  const historyApi = mergeNative(rawChrome.history, {{
    search(_q, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getVisits(_d, cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    addUrl(_d, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    deleteUrl(_d, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    deleteAll(cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    onVisited: makeEvent(),
    onVisitRemoved: makeEvent()
  }});

  const downloadsApi = mergeNative(rawChrome.downloads, {{
    download(opts, cb) {{
      const u = (opts && typeof opts.url === 'string') ? opts.url : '';
      const fn = (opts && typeof opts.filename === 'string') ? opts.filename : '';
      return wrapAsync(rpc('downloads.download', {{ url: u, filename: fn }}).then(id => Number(id) || 1), cb);
    }},
    search(_q, cb) {{ if (typeof _q === 'function') cb = _q; return wrapAsync(Promise.resolve([]), cb); }},
    pause(_id, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    resume(_id, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    cancel(_id, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    show(_id) {{ rpc('downloads.showDefaultFolder', {{}}); }},
    showDefaultFolder() {{ rpc('downloads.showDefaultFolder', {{}}); }},
    onCreated: makeEvent(),
    onChanged: makeEvent(),
    onErased: makeEvent()
  }});

  const sessionsApi = mergeNative(rawChrome.sessions, {{
    MAX_SESSION_RESULTS: 25,
    getRecentlyClosed(_f, cb) {{ if (typeof _f === 'function') cb = _f; return wrapAsync(Promise.resolve([]), cb); }},
    getDevices(_f, cb) {{ if (typeof _f === 'function') cb = _f; return wrapAsync(Promise.resolve([]), cb); }},
    restore(_id, cb) {{ if (typeof _id === 'function') cb = _id; return wrapAsync(Promise.resolve(null), cb); }},
    onChanged: makeEvent()
  }});

  const browsingDataApi = mergeNative(rawChrome.browsingData, {{
    settings(cb) {{ return wrapAsync(Promise.resolve({{ options: {{}}, dataToRemove: {{}}, dataRemovalPermitted: {{}} }}), cb); }},
    remove(_o, _d, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    removeCache(_o, cb) {{ return wrapAsync(Promise.resolve(), cb); }},
    removeCookies(_o, cb) {{ return wrapAsync(Promise.resolve(), cb); }}
  }});

  const powerApi = mergeNative(rawChrome.power, {{
    requestKeepAwake(_level) {{}},
    releaseKeepAwake() {{}}
  }});

  const fontSettingsApi = mergeNative(rawChrome.fontSettings, {{
    getFontList(cb) {{ return wrapAsync(Promise.resolve([]), cb); }},
    getFont(_d, cb) {{ return wrapAsync(Promise.resolve({{ fontId: '' }}), cb); }}
  }});

  // Spy on native runtime.onConnect / onMessage sender.tab.id so action.onClicked & badges
  // match Chromium's real content-script tab IDs (makes Widilo & all port-based extensions work 100%!).
  try {{
    if (rawChrome.runtime && rawChrome.runtime.onConnect && typeof rawChrome.runtime.onConnect.addListener === 'function') {{
      rawChrome.runtime.onConnect.addListener(port => {{ if (port && port.sender) recordSenderTab(port.sender); }});
    }}
    if (rawChrome.runtime && rawChrome.runtime.onMessage && typeof rawChrome.runtime.onMessage.addListener === 'function') {{
      rawChrome.runtime.onMessage.addListener((_msg, sender) => {{ recordSenderTab(sender); }});
    }}
  }} catch(_) {{}}

  // Override runtime.openOptionsPage so options/dashboard ALWAYS open in a Ferrum tab (never an external Edge window!)
  const runtimeApi = overrideNative(
    rawChrome.runtime,
    {{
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
        return wrapAsync(Promise.resolve(), cb);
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
        return wrapAsync(Promise.resolve([]), cb);
      }},
      connectNative(appName) {{
        const onDisconnect = makeEvent();
        const port = {{
          name: String(appName || ''),
          onMessage: makeEvent(),
          onDisconnect,
          postMessage() {{}},
          disconnect() {{}}
        }};
        setTimeout(() => onDisconnect._emit(port), 25);
        return port;
      }},
      sendNativeMessage(_appName, _msg, cb) {{
        return wrapAsync(Promise.resolve(undefined), cb);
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
    permissions: permissionsApi,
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
  // IMPORTANT: NEVER invent `globalThis.browser` for Chrome extensions (preserves webextension-polyfill!).
  // For Mozilla Firefox Add-ons (.xpi / addons.mozilla.org), expose `globalThis.browser = chromeProxy`!
  const IS_FIREFOX_ADDON = {is_firefox};
  if ((typeof G.browser !== 'undefined' && G.browser) || IS_FIREFOX_ADDON) {{
    try {{ Object.defineProperty(G, 'browser', {{ value: chromeProxy, configurable: true, writable: true }}); }} catch(_) {{}}
  }}
}})(typeof globalThis !== 'undefined' ? globalThis : self);
"##,
            base = base_json,
            token = token_json,
            ext_id = ext_json,
            is_firefox = ff_flag,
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

fn write_http_response(stream: &mut std::net::TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Headers: Content-Type, X-Ferrum-Token\r\n\
         Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
         Content-Length: {len}\r\n\
         Connection: close\r\n\r\n\
         {body}",
        status = status,
        len = body.len(),
        body = body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[allow(clippy::too_many_arguments)]
fn handle_http_conn<F>(
    mut stream: std::net::TcpStream,
    expected_token: &str,
    tabs: &Arc<RwLock<Vec<BridgeTab>>>,
    events: &Arc<RwLock<Vec<BridgeTabEvent>>>,
    event_notify: &Arc<(Mutex<u64>, Condvar)>,
    badges: &Arc<RwLock<HashMap<String, BadgeState>>>,
    tab_badges: &Arc<RwLock<HashMap<(String, u64), BadgeState>>>,
    dnr_badge_exts: &Arc<RwLock<HashSet<String>>>,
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
            }
        }
    }

    if request_line.starts_with("OPTIONS ") {
        write_http_response(&mut stream, "204 No Content", "");
        return;
    }

    let mut body_buf = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body_buf).is_err() {
        write_http_response(&mut stream, "400 Bad Request", r#"{"error":"read"}"#);
        return;
    }

    let Ok(req) = serde_json::from_slice::<Value>(&body_buf) else {
        write_http_response(&mut stream, "400 Bad Request", r#"{"error":"json"}"#);
        return;
    };

    let body_token = req.get("token").and_then(|v| v.as_str()).unwrap_or("");
    if hdr_token != expected_token && body_token != expected_token {
        write_http_response(&mut stream, "403 Forbidden", r#"{"error":"auth"}"#);
        return;
    }

    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let ext_id = req
        .get("ext_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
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
            on_cmd(ExtBridgeCmd::CreateTab {
                url: url.clone(),
                active,
            });
            json!({
                "id": 0,
                "windowId": 1,
                "active": active,
                "url": url,
                "status": "loading"
            })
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
        "tabs.sendMessage" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let message = params.get("message").cloned().unwrap_or(Value::Null);
            on_cmd(ExtBridgeCmd::SendMessageToTab { tab_id, message });
            json!(null)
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
        "scripting.executeScript" => {
            let tab_id = params.get("tabId").and_then(|v| v.as_u64());
            let code = params
                .get("code")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !code.is_empty() {
                on_cmd(ExtBridgeCmd::ExecuteScript { tab_id, code });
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
    write_http_response(&mut stream, "200 OK", &body);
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
        let bridge = ExtBridge::start(move |cmd| {
            if let ExtBridgeCmd::ReloadTab { tab_id, .. } = cmd {
                rel_c.store(tab_id.unwrap_or(999), Ordering::Relaxed);
            }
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
        }]);

        let url = format!("{}/rpc", bridge.base_url());
        let q_resp: Value = ureq::post(&url)
            .send_json(json!({
                "token": bridge.token,
                "ext_id": "test-ext",
                "method": "tabs.query",
                "params": { "active": true, "currentWindow": true }
            }))
            .expect("RPC tabs.query failed")
            .into_json()
            .expect("JSON parse failed");
        assert_eq!(q_resp["result"][0]["id"], 42);

        let r_resp: Value = ureq::post(&url)
            .send_json(json!({
                "token": bridge.token,
                "ext_id": "test-ext",
                "method": "tabs.reload",
                "params": { "tabId": 42, "bypassCache": true }
            }))
            .expect("RPC tabs.reload failed")
            .into_json()
            .expect("JSON parse failed");
        assert_eq!(r_resp["result"], true);
        assert_eq!(reloaded.load(Ordering::Relaxed), 42);

        // Verify shim preserves webextension-polyfill compatibility (never unconditionally creates globalThis.browser)
        let shim = bridge.build_shim_js("test-ext", false);
        assert!(shim.contains("if ((typeof G.browser !== 'undefined' && G.browser) || IS_FIREFOX_ADDON)"));
        assert!(shim.contains("IS_FIREFOX_ADDON = false"));
        assert!(shim.contains("rawChrome.tabs.sendMessage"));
        assert!(shim.contains("tabs.captureVisibleTab"));
        assert!(shim.contains("downloads.download"));
        let ff_shim = bridge.build_shim_js("ff-ext", true);
        assert!(ff_shim.contains("IS_FIREFOX_ADDON = true"));
        assert!(shim.contains("overrideNative("));
        assert!(shim.contains("getAllFrames"));
        assert!(shim.contains("webRequest: webRequestApi"));
        assert!(shim.contains("management: managementApi"));
        assert!(shim.contains("const proxyTarget = {}"));
        assert!(shim.contains("action_clicked"));
        assert!(shim.contains("action.setDnrBadgeMode"));
        assert!(shim.contains("probeLiveBase"));
        assert!(shim.contains("if (!rawChrome.storage || !rawChrome.storage.local) OVERRIDES.storage = storageApi;"));
        assert!(!shim.contains("{{"));
        assert!(!shim.contains("}}"));
        assert!(!SHIM_VERSION.is_empty());

        // Verify live DNR badge resolution & action click queue
        bridge.dnr_badge_exts.write().unwrap().insert("ubol".to_string());
        let resolved = bridge.resolve_badges_for_tab(42, 31);
        assert_eq!(resolved.get("ubol").map(|b| b.0.as_str()), Some("31"));
    }
}
