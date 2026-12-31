(function () {
  async function probe(name, fn) {
    const t0 = performance.now();
    try {
      const val = await fn();
      const ms = Math.round(performance.now() - t0);
      return { name, ok: true, detail: JSON.stringify(val) + ' (' + ms + 'ms)' };
    } catch (e) {
      const ms = Math.round(performance.now() - t0);
      return { name, ok: false, detail: String((e && e.message) || e) + ' (' + ms + 'ms)' };
    }
  }

  async function runAll() {
    const rows = document.getElementById('rows');
    const summary = document.getElementById('summary');
    rows.innerHTML = '';
    summary.textContent = 'Exécution en cours...';

    const tests = [
      ['runtime.sendMessage (SW ping)', () => new Promise((res, rej) => {
        chrome.runtime.sendMessage({ type: 'DIAG_PING_SW' }, (r) => {
          if (chrome.runtime.lastError) rej(new Error(chrome.runtime.lastError.message));
          else res(r);
        });
      })],
      ['storage.local set/get', async () => {
        const k = 'diag_' + Date.now();
        await chrome.storage.local.set({ [k]: 42 });
        const got = await chrome.storage.local.get(k);
        await chrome.storage.local.remove(k);
        return got[k];
      }],
      ['tabs.query (active)', async () => {
        const tabs = await chrome.tabs.query({ active: true, currentWindow: true });
        return { count: tabs.length, id: tabs[0] && tabs[0].id, cdpTargetId: tabs[0] && tabs[0].cdpTargetId };
      }],
      ['windows.getCurrent', async () => {
        const w = await chrome.windows.getCurrent();
        return { id: w && w.id, tabs: w && Array.isArray(w.tabs) ? w.tabs.length : 0 };
      }],
      ['permissions.getAll', () => chrome.permissions.getAll()],
      ['permissions.contains (ungranted)', () => chrome.permissions.contains({ origins: ['https://example.com/*'] })],
      ['alarms.create/get/clear', async () => {
        await chrome.alarms.create('diag_a', { delayInMinutes: 10 });
        const a = await chrome.alarms.get('diag_a');
        await chrome.alarms.clear('diag_a');
        return { created: !!a, name: a && a.name };
      }],
      ['scripting.executeScript (isolated)', async () => {
        const tabs = await chrome.tabs.query({ active: true, currentWindow: true });
        const tid = tabs[0] && tabs[0].id;
        return chrome.scripting.executeScript({ target: { tabId: tid }, func: () => ({ title: document.title, sum: 21 + 21 }) });
      }],
      ['tabs.captureVisibleTab', async () => {
        const u = await chrome.tabs.captureVisibleTab({ format: 'png' });
        return { isDataUrl: typeof u === 'string' && u.startsWith('data:image/'), len: u ? u.length : 0 };
      }],
      ['contextMenus.create/removeAll', async () => {
        const id = chrome.contextMenus.create({ id: 'diag_cm', title: 'Ferrum Diag' });
        await chrome.contextMenus.removeAll();
        return { id };
      }],
      ['notifications.create/getAll/clear', async () => {
        const id = await chrome.notifications.create('diag_n', { type: 'basic', title: 'Ferrum Diag', message: 'Test OK' });
        const all = await chrome.notifications.getAll();
        const cleared = await chrome.notifications.clear(id);
        return { id, present: !!all[id], cleared };
      }],
      ['bookmarks.getTree', async () => {
        const tree = await chrome.bookmarks.getTree();
        const bar = tree && tree[0] && tree[0].children && tree[0].children[0];
        return { barCount: bar && Array.isArray(bar.children) ? bar.children.length : 0 };
      }],
      ['history.search', async () => {
        const items = await chrome.history.search({ text: '', maxResults: 5 });
        return { count: Array.isArray(items) ? items.length : 0 };
      }],
      ['downloads.search', async () => {
        const items = await chrome.downloads.search({ limit: 5 });
        return { count: Array.isArray(items) ? items.length : 0 };
      }],
      ['identity.getAuthToken (attendu: erreur)', () => chrome.identity.getAuthToken({})],
      ['offscreen.createDocument (attendu: erreur)', () => chrome.offscreen.createDocument({ url: 'popup.html', reasons: ['TESTING'], justification: 'diag' })]
    ];

    let passed = 0;
    for (const [label, fn] of tests) {
      const r = await probe(label, fn);
      if (r.ok) passed += 1;
      const tr = document.createElement('tr');
      const td1 = document.createElement('td');
      td1.textContent = r.name;
      const td2 = document.createElement('td');
      td2.className = r.ok ? 'ok' : 'err';
      td2.textContent = r.ok ? 'OK' : 'ERR';
      const td3 = document.createElement('td');
      td3.className = 'mono';
      td3.textContent = r.detail;
      tr.append(td1, td2, td3);
      rows.appendChild(tr);
    }
    summary.textContent = passed + '/' + tests.length + ' appels réussis (les 2 derniers doivent échouer proprement sans faux succès).';
  }

  document.getElementById('btn-run').addEventListener('click', runAll);
  runAll();
})();
