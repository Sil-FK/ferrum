// Ferrum MV3 Diagnostic Service Worker
const bootAt = Date.now();
let actionClicks = 0;

chrome.action.onClicked.addListener((tab) => {
  actionClicks += 1;
  chrome.storage.local.set({ diag_last_action_click: { at: Date.now(), tabId: tab && tab.id, url: tab && tab.url, count: actionClicks } });
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg && msg.type === 'DIAG_PING_SW') {
    sendResponse({ ok: true, swBootAt: bootAt, uptimeMs: Date.now() - bootAt, actionClicks });
    return false;
  }
  return undefined;
});
