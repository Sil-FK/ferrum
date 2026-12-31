/// Builds the core Ferrum initialization script injected into every web tab:
/// - 100% Trusted-Types-Safe (works on YouTube, Google, Gmail, Chrome Web Store, Reddit, GitHub!)
/// - Shadow-DOM-Aware Full-Page Instant Translator (viewport-first, live progress, placeholders, MutationObserver)
/// - Universal Password Auto-Capture (1-step & 2-step SPAs) & Shadow-DOM 1-Click Autofill
/// - Complete Docked In-Page Chrome Inspector (Shadow-DOM isolated, every button 100% functional)
/// - Shadow-DOM French Right-Click Context Menu (zero host CSS bleed, zero TrustedHTML errors)
/// - Global Chrome Keyboard Shortcuts Bridge, In-Page Find, Reader Mode & Ad/Tracker Filter
pub fn build_core_tab_script(
    tab_id: u64,
    adblock_enabled: bool,
    blocked_domains_js: &str,
    offer_save_passwords: bool,
    auto_fill_passwords: bool,
    ui_lang: &str,
) -> String {
    let lang = ui_lang.trim().to_ascii_lowercase();
    let (tr_label, tr_code, tr_alt_label, tr_alt_code, af_hdr, af_toast) = match lang.as_str() {
        "tr" => (
            "Türkçeye çevir (anında)",
            "tr",
            "İngilizceye çevir (anında)",
            "en",
            "Ferrum Şifreler — Hızlı Giriş",
            "✓ Giriş bilgileri Ferrum tarafından dolduruldu",
        ),
        "en" => (
            "Translate to English (instant)",
            "en",
            "Translate to French (instant)",
            "fr",
            "Ferrum Passwords — Quick Sign-In",
            "✓ Credentials filled by Ferrum",
        ),
        "es" => (
            "Traducir al español (instantáneo)",
            "es",
            "Traducir al inglés (instantáneo)",
            "en",
            "Ferrum Contraseñas — Acceso rápido",
            "✓ Credenciales completadas por Ferrum",
        ),
        "de" => (
            "Auf Deutsch übersetzen (sofort)",
            "de",
            "Auf Englisch übersetzen (sofort)",
            "en",
            "Ferrum Passwörter — Schnell-Login",
            "✓ Zugangsdaten von Ferrum ausgefüllt",
        ),
        "it" => (
            "Traduci in italiano (istantaneo)",
            "it",
            "Traduci in inglese (istantaneo)",
            "en",
            "Ferrum Password — Accesso rapido",
            "✓ Credenziali compilate da Ferrum",
        ),
        "pt" => (
            "Traduzir para português (instantâneo)",
            "pt",
            "Traduzir para inglês (instantâneo)",
            "en",
            "Ferrum Senhas — Login rápido",
            "✓ Credenciais preenchidas pelo Ferrum",
        ),
        "nl" => (
            "Vertalen naar Nederlands (direct)",
            "nl",
            "Vertalen naar Engels (direct)",
            "en",
            "Ferrum Wachtwoorden — Snel inloggen",
            "✓ Gegevens ingevuld door Ferrum",
        ),
        "ar" => (
            "ترجمة إلى العربية (فوري)",
            "ar",
            "ترجمة إلى الإنجليزية (فوري)",
            "en",
            "Ferrum — تسجيل دخول سريع",
            "✓ تم ملء بيانات الدخول بواسطة Ferrum",
        ),
        "ru" => (
            "Перевести на русский (мгновенно)",
            "ru",
            "Перевести на английский (мгновенно)",
            "en",
            "Пароли Ferrum — Быстрый вход",
            "✓ Данные заполнены Ferrum",
        ),
        _ => (
            "Traduire en français (instantané)",
            "fr",
            "Traduire en anglais (instantané)",
            "en",
            "Ferrum Passwords — Connexion rapide",
            "✓ Identifiants remplis par Ferrum",
        ),
    };
    format!(
        r##"(function() {{
  // Lightweight nested-iframe guard: skip 84 KB full script on ad/embed iframes,
  // but attach a tiny ~1 KB password-capture hook if an embedded auth iframe has a password input!
  if (window.self !== window.top) {{
    if ({offer_save} && !window.__FERRUM_IFRAME_PW__) {{
      window.__FERRUM_IFRAME_PW__ = true;
      let ifUser = '', ifPass = '', ifSent = '';
      const sendIf = () => {{
        const pwEl = document.querySelector('input[type="password"]');
        const pw = (pwEl && pwEl.value) || ifPass;
        if (!pw || pw.length < 2) return;
        const uEl = Array.from(document.querySelectorAll('input[type="email"],input[type="text"],input[type="tel"]')).find(i => i.value && i.value.trim().length >= 2);
        const u = (uEl && uEl.value.trim()) || ifUser || 'Compte';
        const k = location.hostname + '|' + u + '|' + pw.length;
        if (k === ifSent) return;
        ifSent = k;
        try {{ window.ipc.postMessage(JSON.stringify({{ type: 'credential_detected', tab_id: {tab_id}, payload: {{ url: location.href, username: u, password: pw }} }})); }} catch(_) {{}}
      }};
      document.addEventListener('input', (e) => {{
        const t = e.target;
        if (!t || t.tagName !== 'INPUT') return;
        if (t.type === 'password' && t.value.length >= 2) ifPass = t.value;
        else if ((t.type === 'email' || t.type === 'text' || t.type === 'tel') && t.value.trim().length >= 2) ifUser = t.value.trim();
      }}, true);
      document.addEventListener('submit', sendIf, true);
      document.addEventListener('keydown', (e) => {{ if (e.key === 'Enter' && ifPass.length >= 2) sendIf(); }}, true);
      document.addEventListener('click', (e) => {{ if (ifPass.length >= 2 && e.target && e.target.closest && e.target.closest('button,input[type="submit"],[role="button"]')) sendIf(); }}, true);
      window.addEventListener('pagehide', () => {{ if (ifPass.length >= 2) sendIf(); }});
    }}
    return;
  }}
  if (window.__FERRUM_CORE_INIT__) return;
  window.__FERRUM_CORE_INIT__ = true;
  const TAB_ID = {tab_id};
  const OFFER_SAVE = {offer_save};
  const AUTO_FILL = {auto_fill};
  const ADBLOCK = {adblock};
  const BLOCKED_HOSTS = {blocked_domains};

  function postFerrum(type, payload) {{
    try {{
      window.ipc.postMessage(JSON.stringify({{ type, tab_id: TAB_ID, payload }}));
    }} catch(e) {{}}
  }}

  // Fast & crisp first-paint signal: fires on window.load OR immediately after DOMContentLoaded
  // once fonts + visible hero images are painted (single rAF, zero Google loading flicker!).
  let __ferrumPaintSent = false;
  function __ferrumNotifyPainted() {{
    if (__ferrumPaintSent) return;
    __ferrumPaintSent = true;
    requestAnimationFrame(() => postFerrum('page_painted', {{}}));
  }}
  if (document.readyState === 'complete') {{
    __ferrumNotifyPainted();
  }} else {{
    window.addEventListener('load', __ferrumNotifyPainted, {{ once: true }});
    document.addEventListener('DOMContentLoaded', () => {{
      const waitFonts = (document.fonts && document.fonts.status !== 'loaded' && document.fonts.ready)
        ? Promise.race([document.fonts.ready, new Promise(r => setTimeout(r, 20))])
        : Promise.resolve();
      waitFonts.then(() => {{
        const visImgs = Array.from(document.images || [])
          .filter(i => i.offsetWidth >= 80 && i.offsetHeight >= 40)
          .slice(0, 4);
        const imgsReady = visImgs.length === 0
          ? (document.body && document.body.children.length > 0)
          : visImgs.every(i => i.complete);
        if (document.readyState === 'complete' || imgsReady) {{
          __ferrumNotifyPainted();
        }} else {{
          setTimeout(__ferrumNotifyPainted, 35);
        }}
      }});
    }}, {{ once: true }});
  }}

  // Trusted-Types-safe HTML helper (never crashes on YouTube / Google / Gmail CSP!)
  let __ferrumTTPolicy = null;
  try {{
    if (window.trustedTypes && window.trustedTypes.createPolicy) {{
      __ferrumTTPolicy = window.trustedTypes.createPolicy('ferrum-browser-ui', {{
        createHTML: (s) => s
      }});
    }}
  }} catch(_) {{
    try {{
      if (window.trustedTypes && window.trustedTypes.defaultPolicy) {{
        __ferrumTTPolicy = window.trustedTypes.defaultPolicy;
      }}
    }} catch(__) {{}}
  }}

  function setSafeHtml(el, html) {{
    if (!el) return;
    try {{
      el.innerHTML = __ferrumTTPolicy ? __ferrumTTPolicy.createHTML(html) : html;
    }} catch(_) {{
      // Ultra-strict Trusted Types allowlist fallback: parse without triggering innerHTML sink
      try {{
        while (el.firstChild) el.removeChild(el.firstChild);
        const range = document.createRange();
        const frag = range.createContextualFragment(html);
        el.appendChild(frag);
      }} catch(__) {{
        el.textContent = String(html || '').replace(/<[^>]+>/g, ' ');
      }}
    }}
  }}

  function mk(tag, attrs, text) {{
    const el = document.createElement(tag);
    if (attrs) {{
      for (const k in attrs) {{
        if (k === 'className') el.className = attrs[k];
        else if (k === 'style') el.style.cssText = attrs[k];
        else el.setAttribute(k, attrs[k]);
      }}
    }}
    if (text !== undefined) el.textContent = text;
    return el;
  }}

  function copyWithFallback(text) {{
    const s = String(text || '');
    if (navigator.clipboard && navigator.clipboard.writeText) {{
      return navigator.clipboard.writeText(s).catch(() => {{
        const ta = document.createElement('textarea');
        ta.value = s;
        ta.style.cssText = 'position:fixed;left:-9999px;top:-9999px;opacity:0;';
        (document.body || document.documentElement).appendChild(ta);
        ta.select();
        try {{ document.execCommand('copy'); }} catch(_) {{}}
        ta.remove();
      }});
    }}
    const ta = document.createElement('textarea');
    ta.value = s;
    ta.style.cssText = 'position:fixed;left:-9999px;top:-9999px;opacity:0;';
    (document.body || document.documentElement).appendChild(ta);
    ta.select();
    try {{ document.execCommand('copy'); }} catch(_) {{}}
    ta.remove();
    return Promise.resolve();
  }}

  function escHtml(s) {{
    return String(s ?? '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  }}

  function isFerrumOverlayNode(node) {{
    if (!node || !node.closest) return false;
    return !!node.closest('#ferrum-inspector-host, #ferrum-translate-host, #ferrum-ctx-host, #ferrum-autofill-host, #ferrum-inspect-hl, #ferrum-inspect-tip, #ferrum-reader-overlay, #ferrum-cws-host');
  }}

  // Preserve 100% untouched native prototypes (fetch, XHR, console) on YouTube & DRM streaming platforms
  // so BotGuard / PO Token / anti-tamper checks NEVER falsely block playback ("Contenu indisponible")!
  const IS_STRICT_MEDIA = /(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com|googlevideo\.com|twitch\.tv|netflix\.com|disneyplus\.com|primevideo\.com)$/i.test(location.hostname || '');

  // Lightweight ring buffers for the Docked In-Page Inspector (zero CPU waste when Inspector is closed!)
  let inspectorOpenFlag = false;
  const __logs = [];
  const __reqs = [];
  function pushLog(level, args) {{
    if (!inspectorOpenFlag && level !== 'error') return;
    const msg = Array.from(args).map(a => {{
      if (typeof a === 'string') return a;
      try {{ return JSON.stringify(a); }} catch(_) {{ return String(a); }}
    }}).join(' ');
    const d = new Date();
    const time = String(d.getHours()).padStart(2,'0') + ':' + String(d.getMinutes()).padStart(2,'0') + ':' + String(d.getSeconds()).padStart(2,'0');
    __logs.push({{ level, msg, time }});
    if (__logs.length > 120) __logs.shift();
    if (window.__ferrumInspectorRefresh) window.__ferrumInspectorRefresh('console');
  }}
  if (!IS_STRICT_MEDIA) {{
    ['log', 'warn', 'error', 'info'].forEach(lvl => {{
      const orig = console[lvl];
      console[lvl] = function() {{
        if (inspectorOpenFlag || lvl === 'error') pushLog(lvl, arguments);
        return orig && orig.apply(console, arguments);
      }};
    }});
  }}
  window.addEventListener('error', (ev) => pushLog('error', [ev.message || 'Erreur JS']));
  window.addEventListener('unhandledrejection', (ev) => pushLog('error', ['Promise rejetée:', ev.reason]));

  function pushReq(entry) {{
    __reqs.unshift(entry);
    if (__reqs.length > 100) __reqs.pop();
    if (window.__ferrumInspectorRefresh) window.__ferrumInspectorRefresh('network');
  }}

  // =========================================================================
  // 1. AD & TRACKER FILTER + NETWORK INSPECTOR HOOK (O(1) Set + zero XHR hangs!)
  // =========================================================================
  const BLOCKED_SET = new Set(Array.isArray(BLOCKED_HOSTS) ? BLOCKED_HOSTS : []);

  function isBlocked(u) {{
    if (!ADBLOCK || IS_STRICT_MEDIA || !BLOCKED_SET.size) return false;
    try {{
      const url = new URL(u, window.location.href);
      let h = url.hostname.toLowerCase();
      while (h) {{
        if (BLOCKED_SET.has(h)) return true;
        const dot = h.indexOf('.');
        if (dot < 0) break;
        h = h.slice(dot + 1);
      }}
    }} catch(e) {{}}
    return false;
  }}

  if (!IS_STRICT_MEDIA) {{
    const origFetch = window.fetch;
    if (origFetch) {{
      window.fetch = function(input, init) {{
        const u = typeof input === 'string' ? input : (input && input.url ? input.url : '');
        if (u && isBlocked(u)) {{
          postFerrum('ad_blocked', {{ url: u }});
          if (inspectorOpenFlag) pushReq({{ method: (init && init.method) || (input && input.method) || 'GET', url: u, status: 'BLOQUÉ', ms: 0 }});
          return Promise.resolve(new Response('', {{ status: 204 }}));
        }}
        if (!inspectorOpenFlag) {{
          return origFetch.apply(this, arguments);
        }}
        const method = (init && init.method) || (input && input.method) || 'GET';
        const t0 = performance.now();
        return origFetch.apply(this, arguments).then(res => {{
          pushReq({{ method, url: u, status: res.status, ms: Math.round(performance.now() - t0) }});
          return res;
        }}).catch(err => {{
          pushReq({{ method, url: u, status: 'ERR', ms: Math.round(performance.now() - t0) }});
          throw err;
        }});
      }};
    }}

    const origOpen = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function(method, url) {{
      const u = typeof url === 'string' ? url : String(url || '');
      if (u && isBlocked(u)) {{
        postFerrum('ad_blocked', {{ url: u }});
        if (inspectorOpenFlag) pushReq({{ method: method || 'GET', url: u, status: 'BLOQUÉ', ms: 0 }});
        this.__ferrumBlocked = true;
        return;
      }}
      this.__ferrumBlocked = false;
      if (inspectorOpenFlag) {{
        this.__fMethod = method || 'GET';
        this.__fUrl = u;
      }}
      return origOpen.apply(this, arguments);
    }};
    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.send = function() {{
      if (this.__ferrumBlocked) {{
        // CRITICAL: Always settle blocked XHR immediately so websites NEVER hang 10-30s waiting for a timeout!
        const self = this;
        setTimeout(() => {{
          try {{
            Object.defineProperty(self, 'readyState', {{ value: 4, configurable: true }});
            Object.defineProperty(self, 'status', {{ value: 0, configurable: true }});
          }} catch(_) {{}}
          try {{ if (typeof self.onerror === 'function') self.onerror(new ProgressEvent('error')); }} catch(_) {{}}
          try {{ self.dispatchEvent(new ProgressEvent('error')); }} catch(_) {{}}
          try {{ if (typeof self.onloadend === 'function') self.onloadend(new ProgressEvent('loadend')); }} catch(_) {{}}
          try {{ self.dispatchEvent(new ProgressEvent('loadend')); }} catch(_) {{}}
        }}, 0);
        return;
      }}
      if (inspectorOpenFlag) {{
        const t0 = performance.now();
        this.addEventListener('loadend', () => {{
          pushReq({{ method: this.__fMethod || 'GET', url: this.__fUrl || '', status: this.status || 'ERR', ms: Math.round(performance.now() - t0) }});
        }}, {{ once: true }});
      }}
      return origSend.apply(this, arguments);
    }};
  }}

  // Real-time blocked ad/tracker resource detector for DNR extensions (uBlock Origin Lite, youBlock Lite, etc.)
  (function() {{
    const AD_RE = /(doubleclick\.net|googlesyndication\.com|googleadservices\.com|google-analytics\.com|googletagmanager\.com|googletagservices\.com|adservice\.google|pagead|ptracking|\/api\/stats\/ads|\/log_event|taboola\.com|outbrain\.com|criteo\.|adnxs\.com|amazon-adsystem\.com|scorecardresearch\.com|quantserve\.com|hotjar\.com|clarity\.ms|ads\.youtube\.com|ads\.tiktok\.com|pixel\.facebook\.com|connect\.facebook\.net|rubiconproject\.com|pubmatic\.com|openx\.net|adform\.net|adroll\.com|omtrdc\.net|demdex\.net)/i;
    const seenBlocked = new Set();
    let pendingDelta = 0;
    let flushTimer = null;
    function noteBlocked(url) {{
      if (!url || seenBlocked.size > 400) return;
      const key = String(url).slice(0, 180);
      if (seenBlocked.has(key)) return;
      seenBlocked.add(key);
      pendingDelta++;
      if (!flushTimer) {{
        flushTimer = setTimeout(() => {{
          flushTimer = null;
          if (pendingDelta > 0) {{
            const d = pendingDelta;
            pendingDelta = 0;
            postFerrum('dnr_blocked', {{ delta: d }});
          }}
        }}, 250);
      }}
    }}
    try {{
      const po = new PerformanceObserver((list) => {{
        for (const entry of list.getEntries()) {{
          const u = entry.name || '';
          if (entry.transferSize === 0 && entry.encodedBodySize === 0 && entry.duration < 45 && AD_RE.test(u)) {{
            noteBlocked(u);
          }}
        }}
      }});
      po.observe({{ type: 'resource', buffered: true }});
    }} catch(_) {{}}
    window.addEventListener('error', (ev) => {{
      const t = ev && ev.target;
      const src = t && (t.src || t.href);
      if (src && AD_RE.test(src)) noteBlocked(src);
    }}, true);
  }})();

  // Passive YouTube SPA transient-error self-healer:
  // If YouTube shows its transient first-load glitch ("Contenu indisponible, réessayez plus tard" /
  // "This content isn't available, try again later") during SPA navigation, automatically perform a
  // single clean reload per video ID (strictly once via sessionStorage — never loops on deleted videos!).
  if (/(^|\.)youtube\.com$/i.test(location.hostname || '')) {{
    (function() {{
      const ERR_RE = /contenu indisponible|this content isn['’]t available|content unavailable|i[çc]erik kullan[ıi]lam[ıi]yor|contenido no disponible|inhalt nicht verf[üu]gbar/i;
      let retryTimer = null;
      function currentVideoId() {{
        try {{
          const u = new URL(location.href);
          if (u.pathname === '/watch') return u.searchParams.get('v') || '';
          const m = u.pathname.match(/^\/shorts\/([A-Za-z0-9_-]{{6,}})/);
          return m ? m[1] : '';
        }} catch(_) {{ return ''; }}
      }}
      function checkYtPlayabilityError() {{
        const vid = currentVideoId();
        if (!vid) return;
        const key = '__ferrum_yt_retry_' + vid;
        try {{ if (sessionStorage.getItem(key)) return; }} catch(_) {{ return; }}
        const el = document.querySelector('yt-playability-error-supported-renderers, #error-screen, .ytp-error-content-wrap');
        if (!el) return;
        const cs = window.getComputedStyle(el);
        if (!cs || cs.display === 'none' || cs.visibility === 'hidden') return;
        const rect = el.getBoundingClientRect();
        if (rect.width < 40 || rect.height < 20) return;
        const txt = (el.innerText || el.textContent || '').trim();
        if (!txt || !ERR_RE.test(txt)) return;
        try {{ sessionStorage.setItem(key, '1'); }} catch(_) {{}}
        setTimeout(() => {{ try {{ location.replace(location.href); }} catch(_) {{ location.reload(); }} }}, 140);
      }}
      function scheduleCheck() {{
        if (retryTimer) clearTimeout(retryTimer);
        retryTimer = setTimeout(checkYtPlayabilityError, 260);
      }}
      const startObs = () => {{
        const root = document.body || document.documentElement;
        if (!root) return;
        const mo = new MutationObserver(scheduleCheck);
        mo.observe(root, {{ childList: true, subtree: true, attributes: true, attributeFilter: ['hidden', 'style', 'class'] }});
        scheduleCheck();
      }};
      window.addEventListener('yt-navigate-finish', scheduleCheck);
      if (document.body) startObs();
      else document.addEventListener('DOMContentLoaded', startObs, {{ once: true }});
    }})();
  }}

  // =========================================================================
  // 2. FERRUM TRANSLATE — 100% TRUSTED-TYPES-SAFE + SHADOW-DOM FULL-PAGE ENGINE
  // =========================================================================
  const origTextMap = new Map();       // TextNode -> original string
  const origAttrMap = new Map();       // Element -> {{ attr: original }}
  let translatedNodes = new WeakSet(); // Reset cleanly on language switch / restore
  let origTitle = null;
  let translateHost = null;
  let translateShadow = null;
  let translateStatusSpan = null;
  let translateLangSelect = null;
  let currentLang = '';
  let activeTranslateReqId = 0;
  let pendingReqMap = new Map(); // reqId -> {{ mapping, totalUnique, doneUnique }}
  let translateObserver = null;
  let mutationTimer = null;

  const LANG_OPTIONS = [
    ['fr', 'Français'], ['en', 'English'], ['es', 'Español'], ['de', 'Deutsch'],
    ['it', 'Italiano'], ['pt', 'Português'], ['ar', 'العربية'], ['tr', 'Türkçe'],
    ['ru', 'Русский'], ['ja', '日本語'], ['zh-CN', '中文']
  ];

  function showTranslateBar(lang, statusText) {{
    if (!translateHost) {{
      translateHost = mk('div', {{
        id: 'ferrum-translate-host',
        style: 'position:fixed;top:14px;right:14px;z-index:2147483646;pointer-events:auto;'
      }});
      translateShadow = translateHost.attachShadow({{ mode: 'open' }});

      const styleEl = mk('style', null, `
        :host {{ display: block; }}
        .bar {{
          all: initial;
          font-family: "Segoe UI Variable","Segoe UI",system-ui,sans-serif;
          background: rgba(24,26,31,0.97); color: #f1f3f4;
          border: 1px solid rgba(138,180,248,0.5); border-radius: 12px;
          padding: 8px 12px; display: flex; align-items: center; gap: 8px;
          font-size: 12.5px; box-shadow: 0 10px 30px rgba(0,0,0,0.48);
          animation: ftIn 140ms cubic-bezier(0.2,0,0,1);
        }}
        @keyframes ftIn {{ from {{ opacity:0; transform:translateY(-8px); }} to {{ opacity:1; transform:translateY(0); }} }}
        .badge {{
          width: 22px; height: 22px; border-radius: 6px;
          background: rgba(66,133,244,0.22); color: #8ab4f8;
          display: inline-flex; align-items: center; justify-content: center;
          font-weight: 700; font-size: 12px; flex-shrink: 0;
        }}
        .st {{ white-space: nowrap; font-weight: 500; }}
        select {{
          background:#16181d; color:#fff; border:1px solid #3c4043;
          border-radius:7px; padding:4px 7px; font-size:12px; outline:none;
          cursor:pointer; font-family:inherit;
        }}
        button {{
          background:#31343a; color:#eceef2; border:none; border-radius:7px;
          padding:4px 9px; font-size:12px; cursor:pointer; font-family:inherit;
          transition:background 0.12s;
        }}
        button:hover {{ background:#444851; }}
        .cls {{ background:transparent; color:#9aa0a6; font-size:14px; padding:2px 6px; }}
        .cls:hover {{ background:rgba(255,255,255,0.1); color:#fff; }}
      `);

      const bar = mk('div', {{ className: 'bar' }});
      const badge = mk('span', {{ className: 'badge' }}, 'G');
      translateStatusSpan = mk('span', {{ className: 'st' }}, statusText);
      translateLangSelect = mk('select');
      LANG_OPTIONS.forEach(([code, name]) => {{
        const opt = mk('option', {{ value: code }}, name);
        if (code === lang) opt.selected = true;
        translateLangSelect.appendChild(opt);
      }});
      translateLangSelect.onchange = (e) => window.__ferrumTranslatePage(e.target.value);

      const origBtn = mk('button', null, 'Original');
      origBtn.onclick = () => window.__ferrumRestoreOriginal();

      const closeBtn = mk('button', {{ className: 'cls', title: 'Fermer' }}, '✕');
      closeBtn.onclick = () => {{
        if (translateHost) {{
          translateHost.remove();
          translateHost = null;
          translateShadow = null;
          translateStatusSpan = null;
          translateLangSelect = null;
        }}
      }};

      bar.appendChild(badge);
      bar.appendChild(translateStatusSpan);
      bar.appendChild(translateLangSelect);
      bar.appendChild(origBtn);
      bar.appendChild(closeBtn);
      translateShadow.appendChild(styleEl);
      translateShadow.appendChild(bar);
      (document.body || document.documentElement).appendChild(translateHost);
    }} else {{
      if (translateStatusSpan) translateStatusSpan.textContent = statusText;
      if (translateLangSelect && translateLangSelect.value !== lang) translateLangSelect.value = lang;
    }}
  }}

  function stopTranslateObserver() {{
    if (translateObserver) {{ translateObserver.disconnect(); translateObserver = null; }}
    clearTimeout(mutationTimer);
  }}

  window.__ferrumRestoreOriginal = function() {{
    stopTranslateObserver();
    origTextMap.forEach((orig, node) => {{
      try {{ if (node && node.parentNode) node.nodeValue = orig; }} catch(_) {{}}
    }});
    origAttrMap.forEach((attrs, el) => {{
      try {{
        if (!el || !el.isConnected) return;
        for (const k in attrs) el.setAttribute(k, attrs[k]);
      }} catch(_) {{}}
    }});
    if (origTitle !== null) {{ document.title = origTitle; origTitle = null; }}
    translatedNodes = new WeakSet();
    currentLang = '';
    pendingReqMap.clear();
    if (translateHost) {{
      translateHost.remove();
      translateHost = null;
      translateShadow = null;
      translateStatusSpan = null;
      translateLangSelect = null;
    }}
  }};

  const SKIP_TAGS = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'CODE', 'PRE', 'TEXTAREA', 'SELECT', 'SVG', 'MATH', 'TEMPLATE', 'CANVAS', 'VIDEO', 'AUDIO']);
  const SKIP_RE = /^[\d\s.,:;!?+\-*/=()[\]<>@#$%^&_|\\\/•·—–©®™€$£¥%°]+$/;

  function isTranslatableString(s) {{
    const trimmed = (s || '').trim();
    if (trimmed.length < 2 || trimmed.length > 2200) return false;
    if (SKIP_RE.test(trimmed)) return false;
    if (/^https?:\/\/\S+$/i.test(trimmed)) return false;
    return true;
  }}

  function collectDeep(root, onlyNew, visibleItems, otherItems, vh, limit) {{
    if (!root || (visibleItems.length + otherItems.length) >= limit) return;
    const stack = [root];
    while (stack.length && (visibleItems.length + otherItems.length) < limit) {{
      const cur = stack.pop();
      if (!cur) continue;
      if (cur.nodeType === 1) {{
        if (SKIP_TAGS.has(cur.tagName)) continue;
        if (isFerrumOverlayNode(cur)) continue;
        if (cur.getAttribute && cur.getAttribute('translate') === 'no') continue;

        // Also translate input/textarea placeholders & submit button labels!
        if ((cur.tagName === 'INPUT' || cur.tagName === 'TEXTAREA') && !onlyNew) {{
          const ph = origAttrMap.has(cur) && origAttrMap.get(cur).placeholder !== undefined
            ? origAttrMap.get(cur).placeholder
            : cur.getAttribute('placeholder');
          if (ph && isTranslatableString(ph)) {{
            visibleItems.push({{ kind: 'attr', el: cur, attr: 'placeholder', orig: ph }});
          }}
          if (cur.tagName === 'INPUT' && (cur.type === 'submit' || cur.type === 'button')) {{
            const val = origAttrMap.has(cur) && origAttrMap.get(cur).value !== undefined
              ? origAttrMap.get(cur).value
              : cur.getAttribute('value');
            if (val && isTranslatableString(val)) {{
              visibleItems.push({{ kind: 'attr', el: cur, attr: 'value', orig: val }});
            }}
          }}
        }}

        if (cur.shadowRoot) stack.push(cur.shadowRoot);
        const kids = cur.childNodes;
        for (let i = kids.length - 1; i >= 0; i--) stack.push(kids[i]);
      }} else if (cur.nodeType === 11) {{
        // DocumentFragment / ShadowRoot
        const kids = cur.childNodes;
        for (let i = kids.length - 1; i >= 0; i--) stack.push(kids[i]);
      }} else if (cur.nodeType === 3) {{
        if (onlyNew && translatedNodes.has(cur)) continue;
        const p = cur.parentElement;
        if (!p || SKIP_TAGS.has(p.tagName)) continue;
        const raw = origTextMap.has(cur) ? origTextMap.get(cur) : cur.nodeValue;
        if (!isTranslatableString(raw)) continue;
        let isVis = false;
        try {{
          const r = p.getBoundingClientRect();
          isVis = r.width > 0 && r.height > 0 && r.bottom >= -150 && r.top <= vh + 350;
        }} catch(_) {{}}
        const entry = {{ kind: 'text', node: cur, orig: raw }};
        if (isVis) visibleItems.push(entry);
        else otherItems.push(entry);
      }}
    }}
  }}

  function scanAndTranslate(lang, onlyNew) {{
    const visibleItems = [];
    const otherItems = [];
    const vh = window.innerHeight || 900;
    collectDeep(document.body || document.documentElement, onlyNew, visibleItems, otherItems, vh, 3500);
    const ordered = visibleItems.concat(otherItems);

    const uniqueTexts = [];
    const textToIdx = new Map();
    const mapping = [];

    if (!onlyNew && document.title && isTranslatableString(document.title)) {{
      if (origTitle === null) origTitle = document.title;
      const tTrim = origTitle.trim();
      textToIdx.set(tTrim, 0);
      uniqueTexts.push(tTrim);
      mapping.push({{ kind: 'title', orig: origTitle, uIdx: 0 }});
    }}

    ordered.forEach(item => {{
      const orig = item.orig;
      const trimmed = orig.trim();
      if (item.kind === 'text') {{
        if (!origTextMap.has(item.node)) origTextMap.set(item.node, orig);
        translatedNodes.add(item.node);
      }} else if (item.kind === 'attr') {{
        let rec = origAttrMap.get(item.el);
        if (!rec) {{ rec = {{}}; origAttrMap.set(item.el, rec); }}
        if (rec[item.attr] === undefined) rec[item.attr] = orig;
      }}
      let uIdx = textToIdx.get(trimmed);
      if (uIdx === undefined) {{
        uIdx = uniqueTexts.length;
        textToIdx.set(trimmed, uIdx);
        uniqueTexts.push(trimmed);
      }}
      mapping.push({{ ...item, uIdx }});
    }});

    if (!uniqueTexts.length) {{
      if (!onlyNew) showTranslateBar(lang, 'Traduit ✓');
      return;
    }}

    activeTranslateReqId += 1;
    const reqId = activeTranslateReqId;
    pendingReqMap.set(reqId, {{ mapping, totalUnique: uniqueTexts.length, doneUnique: 0 }});
    if (pendingReqMap.size > 12) {{
      const oldest = pendingReqMap.keys().next().value;
      pendingReqMap.delete(oldest);
    }}

    postFerrum('translate_batch', {{
      req_id: reqId,
      target_lang: lang,
      texts: uniqueTexts
    }});
  }}

  window.__ferrumTranslatePage = function(targetLang) {{
    const lang = targetLang || 'fr';
    stopTranslateObserver();
    translatedNodes = new WeakSet();
    currentLang = lang;
    showTranslateBar(lang, 'Traduction...');
    scanAndTranslate(lang, false);

    // Live Chrome-like MutationObserver: automatically translates newly scrolled/loaded SPA content!
    translateObserver = new MutationObserver(() => {{
      if (!currentLang) return;
      clearTimeout(mutationTimer);
      mutationTimer = setTimeout(() => {{
        if (currentLang) scanAndTranslate(currentLang, true);
      }}, 500);
    }});
    if (document.body) {{
      translateObserver.observe(document.body, {{ childList: true, subtree: true }});
    }}
  }};

  window.__ferrumApplyTranslationChunk = function(reqId, pairs) {{
    const req = pendingReqMap.get(reqId);
    if (!req || !Array.isArray(pairs)) return;
    const byIdx = new Map(pairs);
    req.doneUnique = Math.min(req.totalUnique, req.doneUnique + pairs.length);
    req.mapping.forEach(item => {{
      const tr = byIdx.get(item.uIdx);
      if (!tr) return;
      if (item.kind === 'title') {{
        document.title = tr;
      }} else if (item.kind === 'text' && item.node && item.node.parentNode) {{
        const lead = item.orig.match(/^\s*/)[0];
        const trail = item.orig.match(/\s*$/)[0];
        item.node.nodeValue = lead + tr + trail;
      }} else if (item.kind === 'attr' && item.el && item.el.isConnected) {{
        item.el.setAttribute(item.attr, tr);
      }}
    }});
    if (currentLang && translateStatusSpan && req.totalUnique > 0) {{
      const pct = Math.min(99, Math.round((req.doneUnique / req.totalUnique) * 100));
      translateStatusSpan.textContent = `Traduction ${{pct}}%...`;
    }}
  }};

  window.__ferrumTranslationDone = function(reqId) {{
    pendingReqMap.delete(reqId);
    if (currentLang && translateStatusSpan) {{
      translateStatusSpan.textContent = 'Traduit ✓';
    }}
  }};

  // =========================================================================
  // 3. COMPLETE DOCKED IN-PAGE INSPECTOR (SHADOW DOM + TRUSTED-TYPES SAFE!)
  // =========================================================================
  let inspectorHost = null;
  let inspectorShadow = null;
  let highlightBox = null;
  let highlightTip = null;
  let inspectedNode = null;
  let inspectorTab = 'elements';
  let consoleFilter = 'all';
  let pickerActive = false;
  let editingHtml = false;
  const replHistory = [];
  let replHistIdx = -1;

  function computeCssSelector(el) {{
    if (!el || el.nodeType !== 1) return '';
    if (el.id) return '#' + CSS.escape(el.id);
    const parts = [];
    let cur = el;
    while (cur && cur.nodeType === 1 && parts.length < 5) {{
      let part = cur.tagName.toLowerCase();
      if (cur.id) {{ parts.unshift('#' + CSS.escape(cur.id)); break; }}
      if (cur.className && typeof cur.className === 'string') {{
        const cls = cur.className.trim().split(/\s+/).filter(Boolean).slice(0, 2);
        if (cls.length) part += '.' + cls.map(c => CSS.escape(c)).join('.');
      }}
      parts.unshift(part);
      cur = cur.parentElement;
    }}
    return parts.join(' > ');
  }}

  function ensureHighlightOverlay() {{
    if (!highlightBox) {{
      highlightBox = mk('div', {{
        id: 'ferrum-inspect-hl',
        style: 'position:fixed;pointer-events:none;z-index:2147483644;background:rgba(66,133,244,0.22);border:1.5px solid #4285f4;border-radius:2px;display:none;transition:all 0.05s ease;'
      }});
      (document.body || document.documentElement).appendChild(highlightBox);
    }}
    if (!highlightTip) {{
      highlightTip = mk('div', {{
        id: 'ferrum-inspect-tip',
        style: 'position:fixed;pointer-events:none;z-index:2147483645;background:#1e2024;color:#8ab4f8;border:1px solid #4285f4;border-radius:6px;padding:2px 7px;font:600 11px Consolas,monospace;display:none;white-space:nowrap;box-shadow:0 4px 12px rgba(0,0,0,0.4);'
      }});
      (document.body || document.documentElement).appendChild(highlightTip);
    }}
  }}

  function highlightElement(el) {{
    ensureHighlightOverlay();
    if (!el || el.nodeType !== 1 || isFerrumOverlayNode(el)) {{
      highlightBox.style.display = 'none';
      highlightTip.style.display = 'none';
      return;
    }}
    const r = el.getBoundingClientRect();
    highlightBox.style.display = 'block';
    highlightBox.style.left = r.left + 'px';
    highlightBox.style.top = r.top + 'px';
    highlightBox.style.width = r.width + 'px';
    highlightBox.style.height = r.height + 'px';

    const tag = el.tagName.toLowerCase() + (el.id ? '#' + el.id : '');
    highlightTip.textContent = `${{tag}}  ${{Math.round(r.width)}} × ${{Math.round(r.height)}}`;
    highlightTip.style.display = 'block';
    highlightTip.style.left = Math.max(4, Math.min(r.left, window.innerWidth - 200)) + 'px';
    highlightTip.style.top = (r.top > 28 ? r.top - 24 : Math.min(r.bottom + 4, window.innerHeight - 26)) + 'px';
  }}

  function flashBtnText(btn, msg) {{
    if (!btn) return;
    const orig = btn.textContent;
    btn.textContent = msg;
    setTimeout(() => {{ btn.textContent = orig; }}, 1100);
  }}

  function closeInspector() {{
    pickerActive = false;
    editingHtml = false;
    if (highlightBox) {{ highlightBox.remove(); highlightBox = null; }}
    if (highlightTip) {{ highlightTip.remove(); highlightTip = null; }}
    if (inspectorHost) {{ inspectorHost.remove(); inspectorHost = null; inspectorShadow = null; }}
    if (document.body) document.body.style.paddingBottom = '';
  }}

  function renderInspectorBody() {{
    if (!inspectorShadow) return;
    const body = inspectorShadow.querySelector('#fi-body');
    inspectorShadow.querySelectorAll('[data-fitab]').forEach(b => {{
      b.classList.toggle('active', b.dataset.fitab === inspectorTab);
    }});

    if (inspectorTab === 'elements') {{
      const el = inspectedNode && document.contains(inspectedNode) ? inspectedNode : (document.body || document.documentElement);
      inspectedNode = el;
      highlightElement(el);

      const crumbs = [];
      let cur = el;
      while (cur && cur.nodeType === 1 && crumbs.length < 8) {{
        const lbl = cur.tagName.toLowerCase()
          + (cur.id ? '#' + cur.id : '')
          + (cur.className && typeof cur.className === 'string' && cur.className.trim() ? '.' + cur.className.trim().split(/\s+/).slice(0,2).join('.') : '');
        crumbs.unshift({{ node: cur, lbl }});
        cur = cur.parentElement;
      }}

      const children = Array.from(el.children || []).filter(c => !isFerrumOverlayNode(c)).slice(0, 24);
      const isHiddenEl = el.dataset && el.dataset.__ferrumHidden === '1';

      const cs = window.getComputedStyle(el);
      const r = el.getBoundingClientRect();
      const props = [
        ['Dimensions', Math.round(r.width) + ' × ' + Math.round(r.height) + ' px'],
        ['display', cs.display], ['position', cs.position],
        ['color', cs.color], ['background', cs.backgroundColor],
        ['font-family', (cs.fontFamily || '').slice(0, 40)],
        ['font-size', cs.fontSize], ['font-weight', cs.fontWeight],
        ['padding', cs.padding], ['margin', cs.margin],
        ['border-radius', cs.borderRadius], ['z-index', cs.zIndex], ['opacity', cs.opacity]
      ];
      const snippet = (el.outerHTML || '').slice(0, 3000);

      setSafeHtml(body, `
        <div class="split">
          <div class="pane-left">
            <div id="fi-crumbs" class="crumbs"></div>
            <div class="subbar">
              <span class="sec-title">CODE HTML</span>
              <div class="btn-row">
                <button class="fbtn" id="fi-edit-html">${{editingHtml ? 'Annuler' : 'Éditer HTML'}}</button>
                <button class="fbtn" id="fi-copy-html">Copier HTML</button>
                <button class="fbtn" id="fi-copy-sel">Sélecteur</button>
                <button class="fbtn" id="fi-toggle-vis">${{isHiddenEl ? 'Afficher' : 'Masquer'}}</button>
                <button class="fbtn danger" id="fi-del-el">Supprimer</button>
              </div>
            </div>
            <div class="scroll-pad">
              ${{editingHtml ? `
                <textarea id="fi-html-editor" class="code-ta">${{escHtml(el.innerHTML || '')}}</textarea>
                <div style="margin-top:6px;display:flex;gap:6px;">
                  <button class="fbtn primary" id="fi-apply-html">Appliquer les modifications</button>
                </div>
              ` : `<pre class="code-pre">${{escHtml(snippet)}}</pre>`}}
              ${{children.length ? `
                <div class="sec-title" style="margin:12px 0 6px;">ENFANTS DIRECTS (${{children.length}}) — CLIQUER POUR EXPLORER</div>
                <div id="fi-children" class="chips"></div>
              ` : ''}}
            </div>
          </div>
          <div class="pane-right">
            <div class="sec-title" style="margin-bottom:5px;">STYLES INLINE (EN DIRECT)</div>
            <textarea id="fi-style-edit" class="style-ta" placeholder="ex: color: red; background: black;">${{escHtml(el.getAttribute('style') || '')}}</textarea>
            <div style="display:flex;justify-content:space-between;align-items:center;margin:10px 0 6px;gap:6px;">
              <span class="sec-title">STYLES CALCULÉS</span>
              <input id="fi-css-filter" class="mini-inp" placeholder="Filtrer CSS..." />
            </div>
            <div id="fi-css-props">
              ${{props.map(([k,v]) => `<div class="prop-row" data-prop="${{escHtml(k)}}"><span class="pk">${{escHtml(k)}}</span><span class="pv">${{escHtml(v)}}</span></div>`).join('')}}
            </div>
          </div>
        </div>
      `);

      const cBox = body.querySelector('#fi-crumbs');
      if (cBox) {{
        crumbs.forEach((c, idx) => {{
          const btn = mk('span', {{ className: 'crumb' + (idx === crumbs.length - 1 ? ' active' : '') }}, c.lbl);
          btn.onclick = () => {{ editingHtml = false; inspectedNode = c.node; renderInspectorBody(); }};
          cBox.appendChild(btn);
          if (idx < crumbs.length - 1) cBox.appendChild(mk('span', {{ className: 'crumb-sep' }}, '›'));
        }});
      }}

      const chBox = body.querySelector('#fi-children');
      if (chBox) {{
        children.forEach(ch => {{
          const chip = mk('button', {{ className: 'chip' }}, '<' + ch.tagName.toLowerCase() + (ch.id ? '#' + ch.id : '') + '>');
          chip.onclick = () => {{ editingHtml = false; inspectedNode = ch; renderInspectorBody(); }};
          chBox.appendChild(chip);
        }});
      }}

      const editBtn = body.querySelector('#fi-edit-html');
      if (editBtn) editBtn.onclick = () => {{ editingHtml = !editingHtml; renderInspectorBody(); }};
      const applyBtn = body.querySelector('#fi-apply-html');
      if (applyBtn) {{
        applyBtn.onclick = () => {{
          const ta = body.querySelector('#fi-html-editor');
          if (ta) {{ setSafeHtml(el, ta.value); editingHtml = false; renderInspectorBody(); }}
        }};
      }}
      const cpHtml = body.querySelector('#fi-copy-html');
      if (cpHtml) cpHtml.onclick = (e) => {{ copyWithFallback(el.outerHTML || ''); flashBtnText(e.target, 'Copié ✓'); }};
      const cpSel = body.querySelector('#fi-copy-sel');
      if (cpSel) cpSel.onclick = (e) => {{ copyWithFallback(computeCssSelector(el)); flashBtnText(e.target, 'Copié ✓'); }};
      const visBtn = body.querySelector('#fi-toggle-vis');
      if (visBtn) visBtn.onclick = () => {{
        if (el.dataset.__ferrumHidden === '1') {{
          el.style.display = el.dataset.__ferrumPrevDisplay || '';
          delete el.dataset.__ferrumHidden;
        }} else {{
          el.dataset.__ferrumPrevDisplay = el.style.display || '';
          el.style.setProperty('display', 'none', 'important');
          el.dataset.__ferrumHidden = '1';
        }}
        renderInspectorBody();
      }};
      const delBtn = body.querySelector('#fi-del-el');
      if (delBtn) delBtn.onclick = () => {{
        if (el !== document.body && el !== document.documentElement) {{
          const parent = el.parentElement;
          el.remove();
          editingHtml = false;
          inspectedNode = parent || document.body;
          renderInspectorBody();
        }}
      }};
      const stEd = body.querySelector('#fi-style-edit');
      if (stEd) stEd.oninput = (e) => {{ el.setAttribute('style', e.target.value); highlightElement(el); }};
      const cssF = body.querySelector('#fi-css-filter');
      if (cssF) cssF.oninput = (e) => {{
        const q = e.target.value.trim().toLowerCase();
        body.querySelectorAll('.prop-row').forEach(row => {{
          row.style.display = !q || row.dataset.prop.toLowerCase().includes(q) ? 'flex' : 'none';
        }});
      }};
    }}
    else if (inspectorTab === 'console') {{
      const filtered = __logs.filter(l => consoleFilter === 'all' || l.level === consoleFilter);
      setSafeHtml(body, `
        <div class="col-full">
          <div class="subbar">
            <div class="btn-row">
              <button class="fbtn ${{consoleFilter === 'all' ? 'primary' : ''}}" data-cf="all">Tout (${{__logs.length}})</button>
              <button class="fbtn ${{consoleFilter === 'error' ? 'primary' : ''}}" data-cf="error">Erreurs (${{__logs.filter(x=>x.level==='error').length}})</button>
              <button class="fbtn ${{consoleFilter === 'warn' ? 'primary' : ''}}" data-cf="warn">Alertes (${{__logs.filter(x=>x.level==='warn').length}})</button>
              <button class="fbtn ${{consoleFilter === 'info' ? 'primary' : ''}}" data-cf="info">Infos</button>
            </div>
            <button class="fbtn" id="fi-log-clear">Vider</button>
          </div>
          <div id="fi-log-list" class="scroll-pad mono">
            ${{filtered.map(l => {{
              const cls = l.level === 'error' ? 'log-err' : l.level === 'warn' ? 'log-warn' : 'log-ok';
              return `<div class="log-row ${{cls}}"><span class="log-t">${{l.time}}</span><span>${{escHtml(l.msg)}}</span></div>`;
            }}).join('') || '<div class="muted-msg">Console prête — exécute une commande JavaScript ci-dessous (ex: document.title).</div>'}}
          </div>
          <div class="repl-bar">
            <span class="repl-prompt">&gt;</span>
            <input id="fi-repl" type="text" placeholder="Exécuter du JavaScript sur cette page..." />
            <button class="fbtn primary" id="fi-repl-run">Exécuter</button>
          </div>
        </div>
      `);
      const logList = body.querySelector('#fi-log-list');
      if (logList) logList.scrollTop = logList.scrollHeight;
      body.querySelectorAll('[data-cf]').forEach(b => b.onclick = () => {{ consoleFilter = b.dataset.cf; renderInspectorBody(); }});
      const clr = body.querySelector('#fi-log-clear');
      if (clr) clr.onclick = () => {{ __logs.length = 0; renderInspectorBody(); }};

      const replInp = body.querySelector('#fi-repl');
      const runRepl = () => {{
        if (!replInp) return;
        const code = replInp.value.trim();
        if (!code) return;
        replHistory.unshift(code);
        if (replHistory.length > 40) replHistory.pop();
        replHistIdx = -1;
        replInp.value = '';
        pushLog('info', ['> ' + code]);
        try {{
          const res = (0, eval)(code);
          pushLog('log', [res === undefined ? 'undefined' : res]);
        }} catch(err) {{
          pushLog('error', [err.toString()]);
        }}
        renderInspectorBody();
        const nextInp = inspectorShadow && inspectorShadow.querySelector('#fi-repl');
        if (nextInp) nextInp.focus();
      }};
      const runBtn = body.querySelector('#fi-repl-run');
      if (runBtn) runBtn.onclick = runRepl;
      if (replInp) replInp.onkeydown = (e) => {{
        if (e.key === 'Enter') {{ e.preventDefault(); runRepl(); }}
        else if (e.key === 'ArrowUp' && replHistory.length) {{
          e.preventDefault();
          replHistIdx = Math.min(replHistIdx + 1, replHistory.length - 1);
          replInp.value = replHistory[replHistIdx];
        }} else if (e.key === 'ArrowDown') {{
          e.preventDefault();
          replHistIdx = Math.max(replHistIdx - 1, -1);
          replInp.value = replHistIdx >= 0 ? replHistory[replHistIdx] : '';
        }}
      }};
    }}
    else if (inspectorTab === 'network') {{
      setSafeHtml(body, `
        <div class="col-full">
          <div class="subbar">
            <span class="sec-title">REQUÊTES FETCH / XHR (${{__reqs.length}}) — CLIQUER POUR COPIER L'URL</span>
            <button class="fbtn" id="fi-net-clear">Vider</button>
          </div>
          <div class="scroll-pad mono">
            ${{__reqs.map((r, i) => {{
              const ok = Number(r.status) >= 200 && Number(r.status) < 400;
              const col = r.status === 'BLOQUÉ' ? '#fdd663' : ok ? '#34d399' : '#f28b82';
              return `<div class="net-row" data-idx="${{i}}" title="Cliquer pour copier l'URL">
                <span style="min-width:44px;color:#8ab4f8;font-weight:600;">${{escHtml(r.method)}}</span>
                <span style="min-width:58px;color:${{col}};font-weight:600;">${{escHtml(r.status)}}</span>
                <span style="min-width:50px;color:#9aa0a6;">${{r.ms}}ms</span>
                <span class="net-url">${{escHtml(r.url)}}</span>
              </div>`;
            }}).join('') || '<div class="muted-msg">Aucune requête capturée depuis le chargement de la page.</div>'}}
          </div>
        </div>
      `);
      const netClr = body.querySelector('#fi-net-clear');
      if (netClr) netClr.onclick = () => {{ __reqs.length = 0; renderInspectorBody(); }};
      body.querySelectorAll('.net-row').forEach(row => {{
        row.onclick = () => {{
          const req = __reqs[Number(row.dataset.idx)];
          if (req && req.url) {{
            copyWithFallback(req.url);
            const uEl = row.querySelector('.net-url');
            if (uEl) {{
              const orig = uEl.textContent;
              uEl.textContent = '✓ URL copiée : ' + orig;
              setTimeout(() => {{ uEl.textContent = orig; }}, 1000);
            }}
          }}
        }};
      }});
    }}
    else if (inspectorTab === 'storage') {{
      const ls = [];
      const ss = [];
      try {{ for (let i = 0; i < localStorage.length; i++) {{ const k = localStorage.key(i); ls.push([k, localStorage.getItem(k)]); }} }} catch(_) {{}}
      try {{ for (let i = 0; i < sessionStorage.length; i++) {{ const k = sessionStorage.key(i); ss.push([k, sessionStorage.getItem(k)]); }} }} catch(_) {{}}
      const cookies = (document.cookie || '').split(';').map(s => s.trim()).filter(Boolean);

      setSafeHtml(body, `
        <div class="col-full">
          <div class="subbar">
            <span class="sec-title">STOCKAGE LOCAL &amp; COOKIES</span>
            <div class="btn-row">
              <button class="fbtn" id="fi-st-refresh">Actualiser</button>
              <button class="fbtn danger" id="fi-st-clear-ls">Vider LocalStorage</button>
            </div>
          </div>
          <div class="scroll-pad">
            <div class="sec-title" style="margin-bottom:6px;">LOCALSTORAGE (${{ls.length}})</div>
            ${{ls.slice(0, 40).map(([k,v], idx) => `
              <div class="st-row">
                <span class="st-k">${{escHtml(k)}}</span>
                <span class="st-v">${{escHtml((v || '').slice(0, 160))}}</span>
                <button class="fbtn st-cp" data-store="ls" data-idx="${{idx}}">Copier</button>
                <button class="fbtn danger st-del" data-store="ls" data-key="${{escHtml(k)}}">✕</button>
              </div>
            `).join('') || '<div class="muted-msg">LocalStorage vide</div>'}}

            <div class="sec-title" style="margin:12px 0 6px;">SESSIONSTORAGE (${{ss.length}})</div>
            ${{ss.slice(0, 30).map(([k,v], idx) => `
              <div class="st-row">
                <span class="st-k">${{escHtml(k)}}</span>
                <span class="st-v">${{escHtml((v || '').slice(0, 160))}}</span>
                <button class="fbtn st-cp" data-store="ss" data-idx="${{idx}}">Copier</button>
                <button class="fbtn danger st-del" data-store="ss" data-key="${{escHtml(k)}}">✕</button>
              </div>
            `).join('') || '<div class="muted-msg">SessionStorage vide</div>'}}

            <div class="sec-title" style="margin:12px 0 6px;">COOKIES (${{cookies.length}})</div>
            ${{cookies.map(c => `<div class="st-row"><span class="st-v mono" style="flex:1;">${{escHtml(c)}}</span></div>`).join('') || '<div class="muted-msg">Aucun cookie accessible en JavaScript</div>'}}
          </div>
        </div>
      `);
      const refBtn = body.querySelector('#fi-st-refresh');
      if (refBtn) refBtn.onclick = () => renderInspectorBody();
      const clrLs = body.querySelector('#fi-st-clear-ls');
      if (clrLs) clrLs.onclick = () => {{ try {{ localStorage.clear(); }} catch(_) {{}} renderInspectorBody(); }};
      body.querySelectorAll('.st-cp').forEach(b => {{
        b.onclick = () => {{
          const arr = b.dataset.store === 'ls' ? ls : ss;
          const pair = arr[Number(b.dataset.idx)];
          if (pair) {{ copyWithFallback(pair[1] || ''); flashBtnText(b, 'Copié ✓'); }}
        }};
      }});
      body.querySelectorAll('.st-del').forEach(b => {{
        b.onclick = () => {{
          try {{
            if (b.dataset.store === 'ls') localStorage.removeItem(b.dataset.key);
            else sessionStorage.removeItem(b.dataset.key);
          }} catch(_) {{}}
          renderInspectorBody();
        }};
      }});
    }}
  }}

  window.__ferrumInspectorRefresh = function(tabName) {{
    if (inspectorHost && inspectorTab === tabName) renderInspectorBody();
  }};

  window.__ferrumOpenInspector = function(targetEl) {{
    if (targetEl && targetEl.nodeType === 1 && !isFerrumOverlayNode(targetEl)) {{
      inspectedNode = targetEl;
    }} else if (!inspectedNode) {{
      inspectedNode = document.body || document.documentElement;
    }}

    if (!inspectorHost) {{
      inspectorHost = mk('div', {{
        id: 'ferrum-inspector-host',
        style: 'position:fixed;left:0;right:0;bottom:0;height:330px;z-index:2147483646;'
      }});
      inspectorShadow = inspectorHost.attachShadow({{ mode: 'open' }});

      const styleEl = mk('style', null, `
        :host {{ display: block; width: 100%; height: 100%; }}
        * {{ box-sizing: border-box; }}
        .shell {{ font-family: "Segoe UI Variable","Segoe UI",system-ui,sans-serif; font-size: 13px; line-height: 1.4; text-align: left; letter-spacing: normal; width:100%; height:100%; background:#1f2125; color:#eceef2; border-top:2px solid #4285f4; display:flex; flex-direction:column; box-shadow:0 -10px 32px rgba(0,0,0,0.5); position:relative; animation:fiUp 150ms cubic-bezier(0.2,0,0,1); }}
        @keyframes fiUp {{ from {{ opacity:0; transform:translateY(18px); }} to {{ opacity:1; transform:translateY(0); }} }}
        .resizer {{ position:absolute; top:-4px; left:0; right:0; height:6px; cursor:ns-resize; }}
        .hdr {{ display:flex; align-items:center; justify-content:space-between; height:36px; padding:0 10px; background:#282a2f; border-bottom:1px solid #3c4043; flex-shrink:0; }}
        .tabs {{ display:flex; align-items:center; gap:3px; }}
        .tab-btn {{ background:transparent; color:#9aa0a6; border:none; border-bottom:2px solid transparent; padding:8px 11px; font-size:12px; font-weight:500; cursor:pointer; font-family:inherit; }}
        .tab-btn:hover {{ color:#eceef2; }}
        .tab-btn.active {{ color:#8ab4f8; border-bottom-color:#8ab4f8; }}
        .fbtn {{ background:#32353b; color:#eceef2; border:1px solid rgba(255,255,255,0.08); border-radius:6px; padding:4px 9px; font-size:11.5px; cursor:pointer; font-family:inherit; transition:background 0.12s; }}
        .fbtn:hover {{ background:#42464f; }}
        .fbtn.primary {{ background:#1a73e8; border-color:#1a73e8; color:#fff; }}
        .fbtn.primary:hover {{ background:#2b7de9; }}
        .fbtn.danger {{ background:rgba(242,139,130,0.14); border-color:rgba(242,139,130,0.35); color:#f28b82; }}
        .fbtn.danger:hover {{ background:rgba(242,139,130,0.24); }}
        .cls {{ background:transparent; color:#9aa0a6; border:none; font-size:15px; cursor:pointer; padding:3px 7px; border-radius:6px; }}
        .cls:hover {{ background:rgba(255,255,255,0.1); color:#fff; }}
        #fi-body {{ flex:1; overflow:hidden; }}
        .split {{ display:flex; height:100%; overflow:hidden; }}
        .pane-left {{ flex:1.3; display:flex; flex-direction:column; border-right:1px solid #33373e; overflow:hidden; }}
        .pane-right {{ flex:0.85; display:flex; flex-direction:column; overflow:auto; padding:8px 12px; background:#191b1f; }}
        .col-full {{ display:flex; flex-direction:column; height:100%; }}
        .crumbs {{ padding:6px 10px; border-bottom:1px solid #2e3138; font-size:11.5px; display:flex; gap:4px; flex-wrap:wrap; background:#1a1c20; }}
        .crumb {{ cursor:pointer; padding:2px 6px; border-radius:4px; color:#bdc1c6; font-family:Consolas,monospace; }}
        .crumb:hover {{ background:rgba(255,255,255,0.08); color:#fff; }}
        .crumb.active {{ background:rgba(138,180,248,0.22); color:#8ab4f8; }}
        .crumb-sep {{ color:#6b7280; }}
        .subbar {{ display:flex; justify-content:space-between; align-items:center; gap:8px; padding:6px 10px; border-bottom:1px solid #2e3138; background:#222429; flex-shrink:0; flex-wrap:wrap; }}
        .sec-title {{ font-size:11px; color:#8ab4f8; font-weight:600; letter-spacing:0.3px; }}
        .btn-row {{ display:flex; gap:5px; flex-wrap:wrap; align-items:center; }}
        .scroll-pad {{ flex:1; overflow:auto; padding:8px 10px; }}
        .mono {{ font-family:Consolas,monospace; font-size:12px; }}
        .code-pre {{ margin:0; white-space:pre-wrap; word-break:break-all; font-family:Consolas,monospace; font-size:12px; color:#d2e3fc; line-height:1.45; }}
        .code-ta {{ width:100%; height:130px; background:#111317; color:#d2e3fc; border:1px solid #4285f4; border-radius:6px; padding:8px; font-family:Consolas,monospace; font-size:12px; resize:vertical; outline:none; }}
        .style-ta {{ width:100%; height:56px; background:#111317; color:#a7f3d0; border:1px solid #33373e; border-radius:6px; padding:6px 8px; font-family:Consolas,monospace; font-size:11.5px; resize:none; outline:none; }}
        .style-ta:focus {{ border-color:#4285f4; }}
        .mini-inp {{ width:115px; background:#111317; color:#eceef2; border:1px solid #33373e; border-radius:5px; padding:3px 7px; font-size:11px; outline:none; }}
        .prop-row {{ display:flex; justify-content:space-between; gap:8px; padding:3.5px 0; border-bottom:1px solid rgba(255,255,255,0.05); font-size:11.5px; }}
        .pk {{ color:#9aa0a6; }}
        .pv {{ color:#eceef2; font-family:Consolas,monospace; text-align:right; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }}
        .chips {{ display:flex; flex-wrap:wrap; gap:5px; }}
        .chip {{ background:#2c2f36; color:#a7f3d0; border:1px solid rgba(255,255,255,0.08); border-radius:5px; padding:2px 7px; font-family:Consolas,monospace; font-size:11px; cursor:pointer; }}
        .chip:hover {{ background:#3a3e48; border-color:#8ab4f8; }}
        .log-row {{ padding:4px 0; border-bottom:1px solid rgba(255,255,255,0.05); word-break:break-word; }}
        .log-err {{ color:#f28b82; }}
        .log-warn {{ color:#fdd663; }}
        .log-ok {{ color:#eceef2; }}
        .log-t {{ color:#6b7280; margin-right:8px; }}
        .muted-msg {{ color:#7a828e; padding:10px 2px; font-size:12px; }}
        .repl-bar {{ display:flex; align-items:center; gap:8px; padding:6px 10px; border-top:1px solid #33373e; background:#16181c; flex-shrink:0; }}
        .repl-prompt {{ color:#8ab4f8; font-family:Consolas,monospace; font-weight:700; }}
        #fi-repl {{ flex:1; background:transparent; border:none; outline:none; color:#fff; font-family:Consolas,monospace; font-size:12.5px; }}
        .net-row {{ display:flex; gap:10px; padding:5px 6px; border-bottom:1px solid rgba(255,255,255,0.05); align-items:center; cursor:pointer; border-radius:4px; }}
        .net-row:hover {{ background:rgba(255,255,255,0.06); }}
        .net-url {{ flex:1; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; color:#eceef2; }}
        .st-row {{ display:flex; gap:8px; align-items:center; padding:4px 0; border-bottom:1px solid rgba(255,255,255,0.05); font-size:11.5px; }}
        .st-k {{ color:#a7f3d0; min-width:120px; max-width:200px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-family:Consolas,monospace; }}
        .st-v {{ color:#d1d5db; flex:1; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-family:Consolas,monospace; }}
      `);

      const shell = mk('div', {{ className: 'shell' }});
      const resizer = mk('div', {{ id: 'fi-resizer', className: 'resizer' }});
      const hdr = mk('div', {{ className: 'hdr' }});
      const tabs = mk('div', {{ className: 'tabs' }});

      const pickBtn = mk('button', {{ id: 'fi-pick', className: 'fbtn', style: 'margin-right:6px;', title: 'Cliquer sur un élément de la page' }}, 'Sélectionner');
      tabs.appendChild(pickBtn);
      [['elements', 'Éléments'], ['console', 'Console'], ['network', 'Réseau'], ['storage', 'Stockage']].forEach(([id, lbl]) => {{
        const tb = mk('button', {{ className: 'tab-btn', 'data-fitab': id }}, lbl);
        tb.onclick = () => {{ inspectorTab = id; renderInspectorBody(); }};
        tabs.appendChild(tb);
      }});

      const rightBtns = mk('div', {{ className: 'btn-row' }});
      const popBtn = mk('button', {{ id: 'fi-popout', className: 'fbtn', title: 'Ouvrir les DevTools Chromium avancés' }}, 'DevTools +');
      const closeBtn = mk('button', {{ id: 'fi-close', className: 'cls', title: "Fermer l'inspecteur (F12)" }}, '✕');
      rightBtns.appendChild(popBtn);
      rightBtns.appendChild(closeBtn);

      hdr.appendChild(tabs);
      hdr.appendChild(rightBtns);
      const bodyDiv = mk('div', {{ id: 'fi-body' }});

      shell.appendChild(resizer);
      shell.appendChild(hdr);
      shell.appendChild(bodyDiv);
      inspectorShadow.appendChild(styleEl);
      inspectorShadow.appendChild(shell);
      (document.body || document.documentElement).appendChild(inspectorHost);
      if (document.body) document.body.style.paddingBottom = '335px';

      closeBtn.onclick = () => {{ inspectorOpenFlag = false; closeInspector(); }};
      popBtn.onclick = () => postFerrum('shortcut', {{ action: 'devtools_external' }});
      pickBtn.onclick = () => {{
        pickerActive = !pickerActive;
        pickBtn.classList.toggle('primary', pickerActive);
      }};

      let resizing = false;
      resizer.onmousedown = (e) => {{ e.preventDefault(); resizing = true; }};
      window.addEventListener('mousemove', (e) => {{
        if (!resizing || !inspectorHost) return;
        const h = Math.max(200, Math.min(window.innerHeight * 0.8, window.innerHeight - e.clientY));
        inspectorHost.style.height = h + 'px';
        if (document.body) document.body.style.paddingBottom = (h + 5) + 'px';
      }});
      window.addEventListener('mouseup', () => {{ resizing = false; }});
    }}

    inspectorOpenFlag = true;
    inspectorTab = 'elements';
    editingHtml = false;
    renderInspectorBody();
  }};

  window.__ferrumToggleInspector = function() {{
    if (inspectorHost) {{ inspectorOpenFlag = false; closeInspector(); }}
    else window.__ferrumOpenInspector(document.body);
  }};

  document.addEventListener('mousemove', (e) => {{
    if (!pickerActive) return;
    const t = document.elementFromPoint(e.clientX, e.clientY);
    if (t && !isFerrumOverlayNode(t)) highlightElement(t);
  }}, true);
  document.addEventListener('click', (e) => {{
    if (!pickerActive) return;
    if (e.target && isFerrumOverlayNode(e.target)) return;
    e.preventDefault();
    e.stopPropagation();
    pickerActive = false;
    const btn = inspectorShadow && inspectorShadow.querySelector('#fi-pick');
    if (btn) btn.classList.remove('primary');
    inspectedNode = e.target;
    inspectorTab = 'elements';
    editingHtml = false;
    renderInspectorBody();
  }}, true);

  // =========================================================================
  // 4. UNIVERSAL PASSWORD AUTO-CAPTURE (1-STEP & 2-STEP SPAS) + PURE-DOM AUTOFILL
  // =========================================================================
  function setNativeInputValue(el, value) {{
    if (!el) return;
    try {{
      const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
      setter.call(el, value);
    }} catch(e) {{
      el.value = value;
    }}
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
  }}

  function queryAllInputsDeep(root) {{
    const out = [];
    const scope = root || document;
    try {{
      scope.querySelectorAll('input').forEach(i => out.push(i));
      scope.querySelectorAll('*').forEach(el => {{
        if (el.shadowRoot && !isFerrumOverlayNode(el)) {{
          el.shadowRoot.querySelectorAll('input').forEach(i => out.push(i));
        }}
      }});
    }} catch(_) {{}}
    return out;
  }}

  function findLoginFields(root) {{
    const inputs = queryAllInputsDeep(root || document);
    const passInputs = inputs.filter(el =>
      el.type === 'password' && (el.offsetParent !== null || el.getBoundingClientRect().height > 0)
    );
    const passInput = passInputs[0] || inputs.find(el => el.type === 'password') || null;

    const searchInputs = (passInput && passInput.form)
      ? Array.from(passInput.form.querySelectorAll('input'))
      : inputs;

    const scoreUserInput = (el) => {{
      if (el === passInput || el.disabled || el.readOnly) return -1;
      const t = (el.type || 'text').toLowerCase();
      if (!['email', 'text', 'tel', ''].includes(t)) return -1;
      const r = el.getBoundingClientRect();
      if (r.width < 36 || r.height < 12) return -1;
      const sig = ((el.autocomplete || '') + ' ' + (el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || '') + ' ' + (el.getAttribute('aria-label') || '')).toLowerCase();
      if (/search|recherche|ara\b|filter|captcha|otp|2fa|promo|coupon|zip|postal/.test(sig)) return -1;
      if (t === 'email' || /username|email|e-mail|eposta|e-posta|correo|benutzer/.test(sig)) return 10;
      if (/login|user|ident|compte|phone|tel|pseudo|account|kullanici|giris|hesap|uye|telefon|handle|member/.test(sig)) return 8;
      return 4;
    }};

    let bestUser = null;
    let bestScore = -1;
    for (const inp of searchInputs) {{
      const sc = scoreUserInput(inp);
      if (sc > bestScore) {{ bestScore = sc; bestUser = inp; }}
    }}
    if (!bestUser && searchInputs !== inputs) {{
      for (const inp of inputs) {{
        const sc = scoreUserInput(inp);
        if (sc > bestScore) {{ bestScore = sc; bestUser = inp; }}
      }}
    }}
    return {{ userInput: bestUser, passInput }};
  }}

  let lastCapturedKey = '';
  let cachedUsername = '';
  let cachedPassword = '';
  let cachedPasswordTs = 0;
  let passwordWasMounted = false;
  try {{ cachedUsername = sessionStorage.getItem('__ferrum_last_user') || ''; }} catch(_) {{}}

  function rememberUsername(val) {{
    const clean = (val || '').trim();
    if (clean.length >= 2 && clean.length <= 160) {{
      cachedUsername = clean;
      try {{ sessionStorage.setItem('__ferrum_last_user', clean); }} catch(_) {{}}
    }}
  }}

  function scanFallbackUsername(root) {{
    const inputs = queryAllInputsDeep(root || document);
    for (const el of inputs) {{
      const t = (el.type || 'text').toLowerCase();
      if (!['email', 'text', 'tel', ''].includes(t)) continue;
      if (el.disabled || el.readOnly) continue;
      const v = (el.value || '').trim();
      if (v.length < 2 || v.length > 160) continue;
      const sig = ((el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || '')).toLowerCase();
      if (/search|recherche|filter|captcha|otp|promo/.test(sig)) continue;
      return v;
    }}
    return '';
  }}

  function captureCredentials(root) {{
    if (!OFFER_SAVE) return;
    const {{ userInput, passInput }} = findLoginFields(root);
    if (userInput && userInput.value && userInput.value.trim().length > 0) {{
      rememberUsername(userInput.value);
    }}
    const password = (passInput && passInput.value) || cachedPassword;
    const username = (userInput && userInput.value.trim()) || cachedUsername || scanFallbackUsername(root) || 'Compte';
    if (password && password.length >= 2) {{
      const key = window.location.hostname + '|' + username + '|' + password;
      if (key !== lastCapturedKey) {{
        lastCapturedKey = key;
        cachedPassword = '';
        cachedPasswordTs = 0;
        postFerrum('credential_detected', {{ url: window.location.href, username, password }});
      }}
    }}
  }}

  function handleInputTrack(e) {{
    const t = e.target;
    if (!t || t.tagName !== 'INPUT') return;
    const type = (t.type || 'text').toLowerCase();
    if (type === 'password') {{
      passwordWasMounted = true;
      if (t.value && t.value.length >= 2) {{
        cachedPassword = t.value;
        cachedPasswordTs = Date.now();
      }}
    }} else if (type === 'email' || type === 'text' || type === 'tel' || type === '') {{
      const sig = ((t.name || '') + ' ' + (t.id || '') + ' ' + (t.autocomplete || '') + ' ' + (t.placeholder || '') + ' ' + (t.getAttribute('aria-label') || '')).toLowerCase();
      if (!/search|recherche|filter|captcha|otp|promo/.test(sig)) {{
        const hasPwOnPage = !!document.querySelector('input[type="password"]');
        if (type === 'email' || hasPwOnPage || /user|mail|login|ident|compte|phone|account|pseudo|eposta|kullanici|giris|hesap|uye|telefon|correo/.test(sig)) {{
          rememberUsername(t.value);
        }}
      }}
    }}
  }}
  document.addEventListener('input', handleInputTrack, true);
  document.addEventListener('change', handleInputTrack, true);
  document.addEventListener('submit', (e) => captureCredentials(e.target), true);
  document.addEventListener('keydown', (e) => {{
    if (e.key === 'Enter' && e.target && e.target.tagName === 'INPUT') {{
      if (e.target.type === 'password' || cachedPassword.length >= 2) {{
        captureCredentials(e.target.form || document);
      }} else {{
        handleInputTrack(e);
      }}
    }}
  }}, true);
  const onActionClick = (e) => {{
    const btn = e.target && e.target.closest
      ? e.target.closest('button, input[type="submit"], input[type="button"], [role="button"], a[role="button"], [type="submit"]')
      : null;
    if (btn && !isFerrumOverlayNode(btn)) {{
      const {{ passInput }} = findLoginFields(btn.form || document);
      if ((passInput && passInput.value && passInput.value.length >= 2) || cachedPassword.length >= 2) {{
        captureCredentials(btn.form || document);
      }}
    }}
  }};
  document.addEventListener('pointerdown', onActionClick, true);
  document.addEventListener('click', onActionClick, true);
  window.addEventListener('beforeunload', () => {{
    if (cachedPassword.length >= 2) captureCredentials(document);
  }});
  window.addEventListener('pagehide', () => {{
    if (cachedPassword.length >= 2) captureCredentials(document);
  }});

  // Detect React/Vue/Next.js SPA AJAX logins where the login modal closes OR URL changes after typing a password!
  const checkSpaLoginComplete = () => {{
    if (cachedPassword.length >= 2 && (Date.now() - cachedPasswordTs) < 120000) {{
      if (passwordWasMounted && !document.querySelector('input[type="password"]')) {{
        passwordWasMounted = false;
        captureCredentials(document);
      }}
    }}
  }};
  let spaLoginTimer = null;
  const scheduleSpaLoginCheck = () => {{
    if (cachedPassword.length < 2 && !pageCredentials.length) return;
    if (spaLoginTimer) return;
    spaLoginTimer = setTimeout(() => {{
      spaLoginTimer = null;
      checkSpaLoginComplete();
      tryProactiveAutofill();
    }}, 220);
  }};
  const startLoginObserver = () => {{
    if (!document.body || window.__ferrumLoginObs) return;
    try {{
      const obs = new MutationObserver(scheduleSpaLoginCheck);
      obs.observe(document.body, {{ childList: true, subtree: true }});
      window.__ferrumLoginObs = obs;
    }} catch(_) {{}}
  }};
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', startLoginObserver, {{ once: true }});
  else startLoginObserver();

  let pageCredentials = [];
  let autofillHost = null;
  let lastAutoFilledEl = null;
  function removeAutofillPopup() {{ if (autofillHost) {{ autofillHost.remove(); autofillHost = null; }} }}

  window.__ferrumFillCredential = function(username, password, credId) {{
    const {{ userInput, passInput }} = findLoginFields(document);
    if (userInput && username) setNativeInputValue(userInput, username);
    if (passInput && password) setNativeInputValue(passInput, password);
    removeAutofillPopup();
    if (credId) postFerrum('credential_used', {{ id: credId }});
    const host = mk('div', {{ style: 'position:fixed;bottom:24px;right:24px;z-index:2147483647;pointer-events:none;' }});
    const sh = host.attachShadow({{ mode: 'open' }});
    sh.appendChild(mk('style', null, ':host{{display:block;}}.b{{all:initial;display:block;font-family:"Segoe UI",system-ui,sans-serif;background:rgba(24,25,28,0.96);color:#f1f3f4;border:1px solid rgba(138,180,248,0.45);padding:10px 16px;border-radius:12px;font-size:13px;font-weight:500;box-shadow:0 10px 30px rgba(0,0,0,0.45);}}'));
    sh.appendChild(mk('div', {{ className: 'b' }}, '{af_toast}'));
    (document.body || document.documentElement).appendChild(host);
    setTimeout(() => host.remove(), 1800);
  }};

  function showAutofillPopup(anchorEl) {{
    removeAutofillPopup();
    if (!anchorEl || !pageCredentials.length) return;
    const rect = anchorEl.getBoundingClientRect();
    if (rect.width < 10 || rect.height < 8) return;
    const host = mk('div', {{
      id: 'ferrum-autofill-host',
      style: `position:fixed;left:${{Math.max(8, Math.min(rect.left, window.innerWidth - 310))}}px;top:${{Math.min(rect.bottom + 6, window.innerHeight - 160)}}px;width:${{Math.max(264, Math.min(rect.width, 340))}}px;z-index:2147483647;`
    }});
    const sh = host.attachShadow({{ mode: 'open' }});
    sh.appendChild(mk('style', null, `
      :host {{ display: block; }}
      .box {{ all:initial; display:block; font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif; background:#202124; color:#e8eaed; border:1px solid #3c4043; border-radius:12px; padding:6px; box-shadow:0 12px 32px rgba(0,0,0,0.55); }}
      .hdr {{ font-size:11px; color:#8ab4f8; padding:6px 10px 4px; font-weight:600; }}
      .row {{ display:flex; align-items:center; gap:10px; padding:8px 10px; border-radius:8px; cursor:pointer; }}
      .row:hover {{ background:#303134; }}
      .av {{ width:28px; height:28px; border-radius:50%; background:#1a73e8; color:#fff; display:flex; align-items:center; justify-content:center; font-weight:700; font-size:13px; flex-shrink:0; }}
      .info {{ overflow:hidden; flex:1; }}
      .u {{ font-size:13px; font-weight:500; color:#e8eaed; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
      .p {{ font-size:11px; color:#9aa0a6; }}
    `));
    const box = mk('div', {{ className: 'box' }});
    box.appendChild(mk('div', {{ className: 'hdr' }}, '{af_hdr}'));
    pageCredentials.forEach(cred => {{
      const row = mk('div', {{ className: 'row' }});
      row.onmousedown = (ev) => {{ ev.preventDefault(); window.__ferrumFillCredential(cred.username, cred.password, cred.id); }};
      row.appendChild(mk('div', {{ className: 'av' }}, (cred.username || '?')[0].toUpperCase()));
      const info = mk('div', {{ className: 'info' }});
      info.appendChild(mk('div', {{ className: 'u' }}, cred.username || ''));
      info.appendChild(mk('div', {{ className: 'p' }}, '••••••••••••'));
      row.appendChild(info);
      box.appendChild(row);
    }});
    sh.appendChild(box);
    (document.body || document.documentElement).appendChild(host);
    autofillHost = host;
  }}

  function tryProactiveAutofill() {{
    if (!pageCredentials.length) return;
    const {{ userInput, passInput }} = findLoginFields(document);
    const anchor = passInput || userInput;
    if (!anchor) return;
    if (AUTO_FILL && pageCredentials.length === 1) {{
      if (lastAutoFilledEl !== anchor && (!passInput || !passInput.value)) {{
        const c = pageCredentials[0];
        let filled = false;
        if (userInput && !userInput.value && c.username) {{ setNativeInputValue(userInput, c.username); filled = true; }}
        if (passInput && !passInput.value && c.password) {{ setNativeInputValue(passInput, c.password); filled = true; }}
        if (filled) lastAutoFilledEl = anchor;
      }}
    }}
    // If user is already focused on a login field (e.g. auto-focused login page), show the quick picker right away!
    if (document.activeElement && (document.activeElement === userInput || document.activeElement === passInput) && !autofillHost) {{
      if (pageCredentials.length > 1 || !AUTO_FILL) showAutofillPopup(document.activeElement);
    }}
  }}

  window.__ferrumProvideCredentials = function(creds) {{
    pageCredentials = Array.isArray(creds) ? creds : [];
    if (!pageCredentials.length) return;
    tryProactiveAutofill();
    setTimeout(tryProactiveAutofill, 350);
    setTimeout(tryProactiveAutofill, 1200);
  }};

  document.addEventListener('focusin', (e) => {{
    if (!pageCredentials.length) return;
    const t = e.target;
    if (t && t.tagName === 'INPUT' && (t.type === 'password' || t.type === 'email' || t.type === 'text' || t.type === 'tel')) {{
      const {{ userInput, passInput }} = findLoginFields(document);
      if (t === userInput || t === passInput) showAutofillPopup(t);
    }}
  }}, true);
  document.addEventListener('click', (e) => {{
    const t = e.target;
    if (pageCredentials.length && t && t.tagName === 'INPUT' && (t.type === 'password' || t.type === 'email' || t.type === 'text' || t.type === 'tel')) {{
      const {{ userInput, passInput }} = findLoginFields(document);
      if (t === userInput || t === passInput) {{ showAutofillPopup(t); return; }}
    }}
    if (autofillHost && !isFerrumOverlayNode(t) && (!t || t.tagName !== 'INPUT')) removeAutofillPopup();
  }}, true);

  // Clicking on the webpage dismisses any open Chrome-style floating extension popup!
  document.addEventListener('mousedown', (e) => {{
    if (window.self === window.top && !(e.target && isFerrumOverlayNode(e.target))) {{
      postFerrum('page_pointerdown', {{}});
    }}
  }}, true);

  // Instant JS backup for HTML5 fullscreen video (YouTube, Twitch, Netflix, etc.)
  const notifyFs = () => {{
    const active = !!(document.fullscreenElement || document.webkitFullscreenElement);
    postFerrum('fullscreen_changed', {{ active }});
  }};
  document.addEventListener('fullscreenchange', notifyFs, true);
  document.addEventListener('webkitfullscreenchange', notifyFs, true);

  function requestCreds() {{
    if (window.location.href && window.location.href.startsWith('http')) {{
      postFerrum('request_credentials', {{ url: window.location.href }});
    }}
  }}
  let __ferrumLastUrl = '';
  let __ferrumLastTitle = '';
  function notifyPageReady(force) {{
    if (window.self === window.top && window.location.href && window.location.href.startsWith('http')) {{
      const u = window.location.href;
      const t = document.title || '';
      if (force || u !== __ferrumLastUrl || t !== __ferrumLastTitle) {{
        __ferrumLastUrl = u;
        __ferrumLastTitle = t;
        postFerrum('page_ready', {{ url: u, title: t }});
      }}
    }}
  }}

  // Zero-CPU SPA navigation tracker (pushState/replaceState/popstate/title observer — ZERO 450ms timer burn!)
  if (window.self === window.top) {{
    const onSpaCheck = () => {{
      if (document.hidden) return;
      if (window.location.href !== __ferrumLastUrl) {{
        if (cachedPassword.length >= 2) captureCredentials(document);
        notifyPageReady(false);
        requestCreds();
        syncChromeWebStoreUi();
      }} else if ((document.title || '') !== __ferrumLastTitle) {{
        notifyPageReady(false);
        syncChromeWebStoreUi();
      }}
    }};
    const hookHist = (fn) => function() {{
      const res = fn.apply(this, arguments);
      setTimeout(onSpaCheck, 50);
      return res;
    }};
    if (history.pushState) history.pushState = hookHist(history.pushState);
    if (history.replaceState) history.replaceState = hookHist(history.replaceState);
    window.addEventListener('popstate', () => setTimeout(onSpaCheck, 50));
    window.addEventListener('hashchange', () => setTimeout(onSpaCheck, 50));
    const watchTitle = () => {{
      const titleEl = document.querySelector('title');
      if (titleEl) {{
        try {{
          new MutationObserver(() => setTimeout(onSpaCheck, 40)).observe(titleEl, {{ childList: true, characterData: true, subtree: true }});
        }} catch(_) {{}}
      }}
    }};
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', watchTitle, {{ once: true }});
    else watchTitle();
  }}

  // =========================================================================
  // 4b. DIRECT 1-CLICK CHROME WEB STORE INTEGRATION (Pure-DOM Shadow DOM!)
  // =========================================================================
  let cwsHost = null;
  let cwsBtnEl = null;
  let cwsSubEl = null;
  let cwsCurExtId = '';
  let cwsBusy = false;

  function getCwsExtId() {{
    const host = (window.location.hostname || '').toLowerCase();
    const path = window.location.pathname || '';
    if (host === 'chromewebstore.google.com' || host === 'chrome.google.com') {{
      if (!/\/(detail|webstore\/detail)\//i.test(path)) return '';
      const m = path.match(/\/([a-p]{{32}})(?:\/|$)/);
      return m ? m[1] : '';
    }}
    if (host === 'addons.mozilla.org') {{
      const m = path.match(/\/addon\/([^\/?#]+)/i);
      return m ? m[1] : '';
    }}
    return '';
  }}

  function triggerCwsInstall(extId) {{
    if (!extId || cwsBusy) return;
    cwsBusy = true;
    setCwsCardState('loading', 'Téléchargement & installation...');
    postFerrum('install_cws_extension', {{ url: window.location.href, ext_id: extId }});
  }}

  function setCwsCardState(mode, text) {{
    if (!cwsBtnEl || !cwsSubEl) return;
    if (mode === 'loading') {{
      cwsBtnEl.disabled = true;
      cwsBtnEl.style.background = '#1a73e8';
      cwsBtnEl.textContent = 'Installation en cours...';
      cwsSubEl.textContent = text || 'Téléchargement CRX3 + chargement natif Chromium...';
    }} else if (mode === 'done') {{
      cwsBusy = false;
      cwsBtnEl.disabled = false;
      cwsBtnEl.style.background = '#188038';
      cwsBtnEl.textContent = '✓ Installée sur Ferrum !';
      cwsSubEl.textContent = text || 'Activée et épinglée dans ta barre d’outils.';
    }} else if (mode === 'error') {{
      cwsBusy = false;
      cwsBtnEl.disabled = false;
      cwsBtnEl.style.background = '#d93025';
      cwsBtnEl.textContent = 'Réessayer l’installation';
      cwsSubEl.textContent = text || 'Erreur de téléchargement.';
    }} else {{
      cwsBusy = false;
      cwsBtnEl.disabled = false;
      cwsBtnEl.style.background = '#1a73e8';
      cwsBtnEl.textContent = '+ Ajouter à Ferrum';
      cwsSubEl.textContent = 'Installation native Chromium 1 clic';
    }}
  }}

  window.__ferrumCwsStatus = function(extId, mode, msg) {{
    if (!extId || extId === cwsCurExtId) {{
      setCwsCardState(mode, msg);
    }}
  }};

  function syncChromeWebStoreUi() {{
    if (window.self !== window.top) return;
    const extId = getCwsExtId();
    if (!extId) {{
      if (cwsHost) {{ cwsHost.remove(); cwsHost = null; cwsBtnEl = null; cwsSubEl = null; }}
      cwsCurExtId = '';
      cwsBusy = false;
      return;
    }}
    if (extId !== cwsCurExtId) {{
      cwsCurExtId = extId;
      cwsBusy = false;
      if (cwsBtnEl) setCwsCardState('idle', '');
    }}
    if (!cwsHost) {{
      cwsHost = mk('div', {{
        id: 'ferrum-cws-host',
        style: 'position:fixed;bottom:20px;right:22px;z-index:2147483645;pointer-events:auto;'
      }});
      const sh = cwsHost.attachShadow({{ mode: 'open' }});
      sh.appendChild(mk('style', null, `
        :host {{ display: block; }}
        .card {{
          all: initial;
          font-family: "Segoe UI Variable","Segoe UI",system-ui,sans-serif;
          background: rgba(24,26,31,0.97); color: #f1f3f4;
          border: 1.5px solid rgba(66,133,244,0.65); border-radius: 14px;
          padding: 12px 14px; display: flex; align-items: center; gap: 12px;
          box-shadow: 0 12px 34px rgba(0,0,0,0.45);
          animation: cwsPop 150ms cubic-bezier(0.2,0,0,1);
        }}
        @keyframes cwsPop {{ from {{ opacity:0; transform:translateY(10px); }} to {{ opacity:1; transform:translateY(0); }} }}
        .info {{ display: flex; flex-direction: column; gap: 2px; max-width: 240px; }}
        .t {{ font-size: 13px; font-weight: 600; color: #fff; }}
        .s {{ font-size: 11.5px; color: #9aa0a6; line-height: 1.35; }}
        .btn {{
          background: #1a73e8; color: #fff; border: none; border-radius: 9px;
          padding: 9px 15px; font-size: 12.5px; font-weight: 600; cursor: pointer;
          font-family: inherit; white-space: nowrap; transition: filter 0.12s;
        }}
        .btn:hover:not(:disabled) {{ filter: brightness(1.1); }}
        .btn:disabled {{ opacity: 0.78; cursor: wait; }}
      `));
      const card = mk('div', {{ className: 'card' }});
      const info = mk('div', {{ className: 'info' }});
      const isAmo = (window.location.hostname || '').toLowerCase() === 'addons.mozilla.org';
      info.appendChild(mk('span', {{ className: 't' }}, isAmo ? '🦊 Firefox Add-ons • Ferrum' : 'Chrome Web Store • Ferrum'));
      cwsSubEl = mk('span', {{ className: 's' }}, isAmo ? 'Installation directe .xpi Firefox 1 clic' : 'Installation native Chromium 1 clic');
      info.appendChild(cwsSubEl);
      cwsBtnEl = mk('button', {{ className: 'btn' }}, '+ Ajouter à Ferrum');
      cwsBtnEl.onclick = () => triggerCwsInstall(cwsCurExtId);
      card.appendChild(info);
      card.appendChild(cwsBtnEl);
      sh.appendChild(card);
      (document.body || document.documentElement).appendChild(cwsHost);
    }}
  }}

  // Also intercept clicks directly on Chrome Web Store's own "Ajouter à Chrome" / "Add to Chrome" button!
  document.addEventListener('click', (e) => {{
    const extId = getCwsExtId();
    if (!extId) return;
    if (e.target && isFerrumOverlayNode(e.target)) return;
    const btn = e.target && e.target.closest ? e.target.closest('button, [role="button"]') : null;
    if (!btn) return;
    const txt = (btn.textContent || btn.getAttribute('aria-label') || '').trim().toLowerCase();
    if (/ajouter à chrome|add to chrome|ajouter à firefox|add to firefox|installer|obtenir|get extension/i.test(txt) && txt.length < 48) {{
      e.preventDefault();
      e.stopPropagation();
      triggerCwsInstall(extId);
    }}
  }}, true);

  // Lightweight Google Account Profile Auto-Sync (detects signed-in Google photo, name & Gmail!)
  function detectGoogleAccountProfile() {{
    if (window.self !== window.top) return;
    const host = (window.location.hostname || '').toLowerCase();
    if (!/(^|\.)(google\.com|google\.fr|youtube\.com)$/.test(host)) return;
    try {{
      let name = '';
      let email = '';
      let avatar_url = '';

      const acctEls = document.querySelectorAll(
        'a[aria-label*="Google"], a[aria-label*="google"], button[aria-label*="Google"], a[href*="SignOutOptions"], a.gb_B, button#avatar-btn'
      );
      for (const el of acctEls) {{
        const lbl = (el.getAttribute('aria-label') || el.getAttribute('title') || '').trim();
        const emailMatch = lbl.match(/[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{{2,}}/);
        if (emailMatch) {{
          email = emailMatch[0];
          const cleaned = lbl
            .replace(/^Compte Google\s*:?\s*/i, '')
            .replace(/^Google Account\s*:?\s*/i, '')
            .replace(email, '')
            .replace(/[()]/g, '')
            .trim();
          const firstLine = cleaned.split(/\r?\n/)[0].trim();
          if (firstLine.length >= 2 && firstLine.length <= 60) name = firstLine;
        }}
        const img = el.querySelector && el.querySelector('img[src*="googleusercontent.com"]');
        if (img && img.src && img.src.startsWith('https://')) {{
          avatar_url = img.src;
        }}
        if (email || avatar_url) break;
      }}

      if (!avatar_url) {{
        const ogImg = document.querySelector('img[src*="googleusercontent.com/ogw/"], img#img[src*="yt3.ggpht.com"], img[src*="lh3.googleusercontent.com/a/"]');
        if (ogImg && ogImg.src && ogImg.src.startsWith('https://')) avatar_url = ogImg.src;
      }}

      if (email || avatar_url) {{
        const sig = name + '|' + email + '|' + avatar_url;
        if (sig !== window.__ferrumLastGoogleProf) {{
          window.__ferrumLastGoogleProf = sig;
          postFerrum('google_profile_detected', {{ name, email, avatar_url }});
        }}
      }}
    }} catch(_) {{}}
  }}

  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', () => {{
      requestCreds();
      notifyPageReady(true);
      syncChromeWebStoreUi();
      setTimeout(detectGoogleAccountProfile, 1100);
      setTimeout(detectGoogleAccountProfile, 3200);
    }}, {{ once: true }});
  }} else {{
    requestCreds();
    notifyPageReady(true);
    syncChromeWebStoreUi();
    setTimeout(detectGoogleAccountProfile, 1100);
    setTimeout(detectGoogleAccountProfile, 3200);
  }}
  window.addEventListener('load', () => {{
    notifyPageReady(true);
    syncChromeWebStoreUi();
    setTimeout(detectGoogleAccountProfile, 800);
  }}, {{ once: true }});

  // =========================================================================
  // 5. GLOBAL KEYBOARD SHORTCUTS BRIDGE
  // =========================================================================
  window.addEventListener('keydown', (e) => {{
    const ctrl = e.ctrlKey || e.metaKey;
    if (e.key === 'F12' || (ctrl && e.shiftKey && e.key.toLowerCase() === 'i')) {{
      e.preventDefault();
      window.__ferrumToggleInspector();
      return;
    }}
    if (e.key === 'F11') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'fullscreen' }}); return; }}
    if (e.key === 'F5' || (ctrl && e.key.toLowerCase() === 'r')) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'reload' }}); return; }}
    if (e.altKey && e.key === 'ArrowLeft') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'back' }}); return; }}
    if (e.altKey && e.key === 'ArrowRight') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'forward' }}); return; }}
    if (e.altKey && e.key.toLowerCase() === 't') {{ e.preventDefault(); window.__ferrumTranslatePage('fr'); return; }}
    if (e.altKey && e.key.toLowerCase() === 'p') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'passwords_panel' }}); return; }}
    if (e.altKey && e.shiftKey && e.key.toLowerCase() === 'r') {{ e.preventDefault(); window.__ferrumToggleReader && window.__ferrumToggleReader(); return; }}
    if (e.altKey && e.key.toLowerCase() === 'd') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'detach_tab' }}); return; }}
    if (!ctrl) return;
    const k = e.key.toLowerCase();
    if (k === 's') {{ e.preventDefault(); postFerrum('save_page_html', {{ title: document.title || 'page', html: document.documentElement.outerHTML }}); }}
    else if (k === 'u') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'view_source' }}); }}
    else if (k === 't' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'reopen_tab' }}); }}
    else if (k === 'a' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'tab_search' }}); }}
    else if (k === 't') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'new_tab' }}); }}
    else if (k === 'n' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'new_incognito_window' }}); }}
    else if (k === 'n') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'new_window' }}); }}
    else if (k === 'q' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'quit' }}); }}
    else if (e.key === 'Delete' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'clear_data' }}); }}
    else if (k === 'w') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'close_tab' }}); }}
    else if (k === 'l') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'focus_omnibox' }}); }}
    else if (k === 'f') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'find' }}); }}
    else if (k === 'h') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'history' }}); }}
    else if (k === 'j') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'downloads' }}); }}
    else if (k === 'd') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'bookmark' }}); }}
    else if (k === 'b' && e.shiftKey) {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'toggle_bookmarks_bar' }}); }}
    else if (k === '=' || k === '+') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'zoom_in' }}); }}
    else if (k === '-') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'zoom_out' }}); }}
    else if (k === '0') {{ e.preventDefault(); postFerrum('shortcut', {{ action: 'zoom_reset' }}); }}
    else if (e.key === 'Tab') {{ e.preventDefault(); postFerrum('shortcut', {{ action: e.shiftKey ? 'prev_tab' : 'next_tab' }}); }}
  }}, true);

  // =========================================================================
  // 6. IN-PAGE FIND & READER MODE
  // =========================================================================
  window.__ferrumFind = function(query, backward) {{
    if (!query) return;
    try {{ window.find(query, false, !!backward, true, false, false, false); }} catch(e) {{}}
  }};

  window.__ferrumToggleReader = function() {{
    const existing = document.getElementById('ferrum-reader-overlay');
    if (existing) {{ existing.remove(); return; }}
    const article = document.querySelector('article, main, [role="main"]') || document.body;
    const title = document.title || 'Mode Lecture';
    const overlay = mk('div', {{
      id: 'ferrum-reader-overlay',
      style: 'position:fixed;inset:0;z-index:2147483646;background:#18191c;color:#e6e8ec;overflow-y:auto;padding:48px 24px;font-family:Georgia,"Times New Roman",serif;line-height:1.8;font-size:19px;'
    }});
    const wrap = mk('div', {{ style: 'max-width:740px;margin:0 auto;' }});
    const topBar = mk('div', {{ style: 'display:flex;justify-content:space-between;align-items:center;margin-bottom:28px;font-family:system-ui,sans-serif;border-bottom:1px solid #2e3138;padding-bottom:14px;' }});
    topBar.appendChild(mk('span', {{ style: 'color:#8ab4f8;font-size:13px;font-weight:600;' }}, 'Mode Lecture Ferrum'));
    const qBtn = mk('button', {{ style: 'background:#303134;color:#e8eaed;border:none;padding:7px 14px;border-radius:8px;cursor:pointer;font-size:13px;' }}, '✕ Quitter');
    qBtn.onclick = () => overlay.remove();
    topBar.appendChild(qBtn);
    wrap.appendChild(topBar);
    wrap.appendChild(mk('h1', {{ style: 'font-size:32px;line-height:1.25;margin-bottom:24px;color:#fff;' }}, title));
    const bodyEl = mk('div', {{ style: 'color:#d4d8df;white-space:pre-line;' }});
    bodyEl.textContent = article ? (article.innerText || '') : '';
    wrap.appendChild(bodyEl);
    overlay.appendChild(wrap);
    (document.body || document.documentElement).appendChild(overlay);
  }};

  // =========================================================================
  // 7. PURE-DOM SHADOW CONTEXT MENU (ZERO CSS BLEED + ZERO TRUSTED-TYPES ERRORS!)
  // =========================================================================
  let ctxHost = null;
  function closeCtxMenu() {{ if (ctxHost) {{ ctxHost.remove(); ctxHost = null; }} }}
  document.addEventListener('click', closeCtxMenu, true);
  document.addEventListener('scroll', closeCtxMenu, true);
  document.addEventListener('keydown', (e) => {{
    if (e.key === 'Escape') {{
      closeCtxMenu();
      const reader = document.getElementById('ferrum-reader-overlay');
      if (reader) reader.remove();
    }}
  }}, true);

  document.addEventListener('contextmenu', (e) => {{
    if (e.shiftKey) return;
    if (e.target && isFerrumOverlayNode(e.target)) return;
    e.preventDefault();
    closeCtxMenu();

    const target = e.target;
    const linkEl = target && target.closest ? target.closest('a[href]') : null;
    const imgEl = target && target.closest ? target.closest('img[src]') : null;
    const editable = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
    const selText = (window.getSelection ? window.getSelection().toString() : '').trim();

    const isDark = window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
    const bg = isDark ? '#25272b' : '#ffffff';
    const fg = isDark ? '#f1f3f4' : '#1f2328';
    const muted = isDark ? '#9aa0a6' : '#5f6368';
    const hov = isDark ? 'rgba(255,255,255,0.1)' : 'rgba(26,115,232,0.09)';
    const sep = isDark ? 'rgba(255,255,255,0.12)' : 'rgba(0,0,0,0.1)';

    const host = mk('div', {{ id: 'ferrum-ctx-host', style: 'position:fixed;inset:0;z-index:2147483647;pointer-events:none;' }});
    const sh = host.attachShadow({{ mode: 'open' }});
    sh.appendChild(mk('style', null, `
      :host {{ display: block; }}
      * {{ box-sizing: border-box; }}
      .menu {{
        all: initial;
        display: block;
        position: fixed;
        z-index: 2147483647;
        pointer-events: auto;
        font-family: "Segoe UI Variable","Segoe UI",system-ui,sans-serif;
        min-width: 276px; max-width: 336px; max-height: calc(100vh - 16px); overflow-y: auto;
        padding: 6px;
        border-radius: 12px; background: ${{bg}}; color: ${{fg}};
        border: 1px solid ${{sep}};
        box-shadow: 0 12px 38px rgba(0,0,0,0.34), 0 2px 8px rgba(0,0,0,0.16);
        font-size: 13px; font-weight: 400; user-select: none; line-height: 1.35;
        animation: ctxPop 100ms cubic-bezier(0.2, 0, 0, 1);
      }}
      @keyframes ctxPop {{ from {{ opacity:0; transform:scale(0.96); }} to {{ opacity:1; transform:scale(1); }} }}
      .sep {{ height: 1px; background: ${{sep}}; margin: 5px 8px; }}
      .item {{
        display: flex; align-items: center; justify-content: space-between; gap: 18px;
        padding: 7px 12px; border-radius: 7px; cursor: pointer; color: ${{fg}};
        transition: background 0.1s ease;
      }}
      .item:hover {{ background: ${{hov}}; }}
      .lbl {{ white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: ${{fg}}; font-weight: 450; }}
      .kbd {{ font-size: 11.5px; color: ${{muted}}; flex-shrink: 0; font-weight: 400; }}
    `));
    const menu = mk('div', {{ className: 'menu' }});

    function addSep() {{ menu.appendChild(mk('div', {{ className: 'sep' }})); }}
    function addItem(label, kbd, onClick) {{
      const btn = mk('div', {{ className: 'item' }});
      btn.appendChild(mk('span', {{ className: 'lbl' }}, label));
      if (kbd) btn.appendChild(mk('span', {{ className: 'kbd' }}, kbd));
      btn.onmousedown = (ev) => {{ ev.preventDefault(); ev.stopPropagation(); closeCtxMenu(); onClick(); }};
      menu.appendChild(btn);
    }}

    if (linkEl && linkEl.href && !linkEl.href.startsWith('javascript:')) {{
      addItem('Ouvrir le lien dans un nouvel onglet', '', () => postFerrum('open_in_new_tab', {{ url: linkEl.href }}));
      addItem('Copier l’adresse du lien', '', () => copyWithFallback(linkEl.href));
      addSep();
    }}
    if (imgEl && imgEl.src) {{
      addItem('Ouvrir l’image dans un nouvel onglet', '', () => postFerrum('open_in_new_tab', {{ url: imgEl.src }}));
      addItem('Copier l’adresse de l’image', '', () => copyWithFallback(imgEl.src));
      addSep();
    }}
    if (selText) {{
      addItem('Copier', 'Ctrl+C', () => copyWithFallback(selText));
      const shortSel = selText.length > 20 ? selText.slice(0, 20) + '…' : selText;
      addItem('Rechercher « ' + shortSel + ' » sur Google', '', () => postFerrum('search_google', {{ query: selText }}));
      addSep();
    }}
    if (editable) {{
      addItem('Coller', 'Ctrl+V', () => {{
        if (navigator.clipboard && navigator.clipboard.readText) {{
          navigator.clipboard.readText().then(txt => {{
            if (!txt) return;
            target.focus();
            document.execCommand('insertText', false, txt);
          }}).catch(() => document.execCommand('paste'));
        }} else {{ document.execCommand('paste'); }}
      }});
      addItem('Tout sélectionner', 'Ctrl+A', () => {{ target.focus(); target.select && target.select(); }});
      addSep();
    }}

    addItem('Retour', 'Alt+Gauche', () => window.history.back());
    addItem('Avancer', 'Alt+Droite', () => window.history.forward());
    addItem('Actualiser', 'Ctrl+R', () => window.location.reload());
    addSep();
    addItem('{tr_label}', 'Alt+T', () => window.__ferrumTranslatePage('{tr_code}'));
    addItem('{tr_alt_label}', '', () => window.__ferrumTranslatePage('{tr_alt_code}'));
    if (currentLang) {{
      addItem('Afficher la page originale', '', () => window.__ferrumRestoreOriginal());
    }}
    addSep();
    addItem('Enregistrer sous...', 'Ctrl+S', () => postFerrum('save_page_html', {{ title: document.title || 'page', html: document.documentElement.outerHTML }}));
    addItem('Imprimer...', 'Ctrl+P', () => window.print());
    addItem('Ouvrir en mode Lecture', 'Alt+Maj+R', () => window.__ferrumToggleReader && window.__ferrumToggleReader());
    addItem('Créer un QR code pour cette page', '', () => postFerrum('shortcut', {{ action: 'qr_code' }}));
    addSep();
    addItem('Afficher le code source', 'Ctrl+U', () => postFerrum('shortcut', {{ action: 'view_source' }}));
    addItem('Inspecter (sur cette page)', 'F12', () => window.__ferrumOpenInspector(target));

    sh.appendChild(menu);
    (document.body || document.documentElement).appendChild(host);
    const r = menu.getBoundingClientRect();
    const x = Math.max(8, Math.min(e.clientX, window.innerWidth - r.width - 8));
    const y = Math.max(8, Math.min(e.clientY, window.innerHeight - r.height - 8));
    menu.style.left = x + 'px';
    menu.style.top = y + 'px';
    ctxHost = host;
  }}, true);
}})();
"##,
        tab_id = tab_id,
        offer_save = if offer_save_passwords { "true" } else { "false" },
        auto_fill = if auto_fill_passwords { "true" } else { "false" },
        adblock = if adblock_enabled { "true" } else { "false" },
        blocked_domains = blocked_domains_js,
        tr_label = tr_label,
        tr_code = tr_code,
        tr_alt_label = tr_alt_label,
        tr_alt_code = tr_alt_code,
        af_hdr = af_hdr,
        af_toast = af_toast,
    )
}
