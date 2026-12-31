# Compatibilité des extensions Chrome dans Ferrum (WebView2 + Rust)

> **Important** : Ferrum ne promet **pas** une compatibilité à 100 % avec Google Chrome. Ce document liste honnêtement ce qui est natif dans Microsoft Edge WebView2, ce qui est émulé et testé par Ferrum, et ce qui reste techniquement impossible ou non supporté (renvoyant désormais une erreur explicite, jamais un faux succès).

---

## 1. Couverture des API `chrome.*` (audit sur les 15 extensions installées)

Audit réalisé par scan du code JavaScript réel dans `%APPDATA%\FerrumBrowser\extensions_store\` (uBlock Origin Lite, Adblock Plus, Dark Reader, Auto Refresh Web, UrbanVPN, Chrome Capture, iCloud Bookmarks, iCloud Passwords, Video Download Helper, Snakou, etc.).

| API `chrome.*` | Extensions qui l'utilisent | Statut dans Ferrum | Détails & Preuve |
| :--- | :---: | :--- | :--- |
| `chrome.runtime` | 15 | **Natif WebView2 + pont Ferrum** | `getURL`, `getManifest`, `id`, `sendMessage`, `onConnect`, `onMessage` natifs ; Ferrum ajoute `openOptionsPage` (onglet Ferrum), `lastError` synthétique et le filtrage des messages internes `ferrum-relay.html`. |
| `chrome.tabs` | 14 | **Émulé (testé) + natif `sendMessage`/`connect`** | `query`, `get`, `getCurrent`, `reload`, `update`, `create` (vrai ID Ferrum), `remove`, `captureVisibleTab` (vrai `CapturePreview`), événements `onUpdated/Removed/Activated/Created` prouvés par `test_live_ext_bridge_http_rpc_roundtrip`. `sendMessage`/`connect` passent par Chromium natif puis rejettent avec `"Could not establish connection. Receiving end does not exist."` si aucun destinataire n'existe. `goBack`, `goForward`, `duplicate`, `move`, `discard`, `group`, `ungroup`, `getZoom`, `setZoom` renvoient une erreur explicite. |
| `chrome.storage` | 13 | **Natif WebView2** | `storage.local`, `storage.sync`, `storage.session`, `storage.onChanged` laissés 100 % intacts quand WebView2 les expose. |
| `chrome.scripting` | 9 | **Natif + CDP monde isolé (testé)** | `executeScript` essaie le natif si l'ID natif est mappé, sinon exécute via CDP `Page.getFrameTree` -> `Page.createIsolatedWorld` -> `Runtime.evaluate(returnByValue: true, awaitPromise: true)` et renvoie le vrai résultat ou une erreur claire. `insertCSS` supporté. `registerContentScripts` / `removeCSS` natifs si présents sinon erreur explicite. |
| `chrome.action` / `browserAction` | 9 (+2) | **Émulé (testé)** | Badges par onglet/globaux + `onClicked` avec réveil MV3 via `ferrum-relay.html` + déduplication par `seq`. |
| `chrome.i18n` | 8 | **Natif WebView2** | Résolution native `_locales/<lang>/messages.json`. |
| `chrome.permissions` | 6 | **Natif WebView2 prioritaire + fallback honnête** | `mergeNative(rawChrome.permissions, permissionsFallback)` : délègue au natif dès qu'exposé ; en fallback, lit le manifeste réel (hors `http://127.0.0.1/*`), sans jamais accorder fictivement des permissions non détenues. |
| `chrome.offscreen` | 6 | **Natif si exposé, sinon impossible** | WebView2 ne fournit pas d'hôte de document offscreen MV3 autonome dans `wry` ; les méthodes manquantes rejettent et journalisent l'appel. |
| `chrome.dom` | 5 | **Natif WebView2** | `openOrClosedShadowRoot` exposé nativement par Chromium. |
| `chrome.windows` | 5 | **Émulé (testé)** | `get`, `getCurrent`, `getLastFocused`, `getAll`, `update`, `create` (attend le vrai `tabs.create` avec vrai ID d'onglet). `remove` rejette avec erreur explicite. |
| `chrome.alarms` | 4 | **Natif WebView2 prioritaire + fallback timer** | `mergeNative(rawChrome.alarms, alarmsFallback)` : conserve `chrome.alarms` natif de WebView2 lorsqu'il existe. |
| `chrome.commands` | 4 | **Natif si exposé, sinon non supporté** | Raccourcis globaux d'extension non branchés au niveau OS par WebView2 ; rejette si absent. |
| `chrome.declarativeNetRequest` | 4 | **Natif WebView2 + badge Ferrum** | Filtrage réseau natif Chromium ; `setExtensionActionOptions` relié au compteur de badge Ferrum. |
| `chrome.contextMenus` | 3 (5 manifests) | **Émulé (testé)** | `create`, `update`, `remove`, `removeAll` stockés par extension côté Rust (`test_live_ext_bridge_http_rpc_roundtrip`). |
| `chrome.management` | 3 | **Partiel (`getSelf`)** | `getSelf` lit le manifeste réel ; `getAll`/`setEnabled`/`uninstallSelf` rejettent si non natifs. |
| `chrome.webNavigation` | 3 | **Natif + `getAllFrames`/`getFrame`** | `getAllFrames`/`getFrame` résolus depuis l'onglet Ferrum réel. |
| `chrome.identity` | 3 | **Impossible** | Requiert le compte Google intégré et le flux OAuth propriétaire de Google Chrome ; rejette avec erreur explicite. |
| `chrome.downloads` | 2 | **Émulé sur vraies données (testé)** | `download`, `search`, `pause`, `resume`, `cancel`, `show`, `showDefaultFolder` reliés à `storage.downloads` et au contrôleur `ICoreWebView2DownloadOperation`. |
| `chrome.notifications` | 2 (4 manifests) | **Émulé sur vraies données (testé)** | `create`, `clear`, `getAll` reliés au système de notifications/toast réel de Ferrum (`test_live_ext_bridge_http_rpc_roundtrip`). |
| `chrome.bookmarks` | 1 | **Émulé sur vraies données (testé)** | `getTree`, `getSubTree`, `get`, `getChildren`, `getRecent`, `search`, `create`, `update`, `remove` reliés au vrai `storage.bookmarks` de Ferrum. |
| `chrome.history` | — | **Émulé sur vraies données (testé)** | `search`, `addUrl`, `deleteUrl`, `deleteAll` reliés au vrai `storage.history` de Ferrum. |
| `chrome.cookies` | 1 | **Natif WebView2 si exposé, sinon erreur** | Non émulé en faux tableau vide ; utilise le natif WebView2 sinon erreur explicite. |
| `chrome.privacy` / `chrome.proxy` | 2 / 1 | **Natif si exposé, sinon impossible** | WebView2 n'expose pas de contrôle proxy/privacy par extension ; rejette proprement au lieu de simuler un réglage inactif. |
| `chrome.sidePanel` | 1 | **Impossible** | Pas d'API Chromium SidePanel hôte dans WebView2 ; rejette proprement. |
| `chrome.tabCapture` / `desktopCapture` | 1 | **Impossible** | Capture de flux `MediaStream` par onglet réservée au navigateur Chrome complet ; utiliser `tabs.captureVisibleTab` pour les captures d'image. |
| `chrome.runtime.connectNative` | 2 (iCloud) | **Limité par l'OS / hôte tiers** | Les hôtes natifs Apple iCloud vérifient la signature binaire (`chrome.exe`/`msedge.exe`) et refusent les exécutables tiers. |
| `chrome.userScripts` / `devtools` | 1 / 2 | **Impossible / Natif DevTools uniquement** | `userScripts` non exposé dans WebView2. |

---

## 2. Évaluation technique du réveil Service Worker MV3 (Étape 4)

Trois mécanismes ont été évalués contre notre stack réelle (`webview2-com 0.36.0` + EdgeWebView2 Runtime) :

1. **`ferrum-relay.html` + `ferrum-relay.js` dans une WebView cachée (RETENU & IMPLÉMENTÉ)** :
   - Lors d'un clic sur l'icône d'une extension, une WebView cachée 2x2 charge `extension://<runtime_id>/ferrum-relay.html#<payload>` (exclu de `web_accessible_resources`, conforme CSP MV3 sans script inline).
   - `ferrum-relay.js` appelle `chrome.runtime.sendMessage(...)`, ce qui réveille nativement un Service Worker MV3 endormi après > 30 s d'inactivité.
   - Le shim intercepte `__ferrum_internal_relay: true`, déduplique par `seq` (évite tout double déclenchement avec le long-poll HTTP), redémarre la pompe d'événements et filtre ces messages pour qu'ils n'atteignent **jamais** les listeners `chrome.runtime.onMessage` de l'extension.
2. **`AreWebViewScriptApisEnabledForServiceWorkers` + `ServiceWorkerManager` (NON DISPONIBLE dans `webview2-com 0.36`)** :
   - Vérifié directement dans `webview2-com-sys 0.36.0` (`bindings.rs`) : ces interfaces expérimentales WebView2 ne sont pas encore générées dans la crate. Leur utilisation imposerait soit un fork/upgrade vers des interfaces prerelease instables, soit des vtables COM manuelles fragiles.
3. **CDP `Target.attachToTarget` + `Runtime.addBinding` pour remplacer le serveur HTTP (NON VIABLE sans faille de sécurité)** :
   - `ICoreWebView2::CallDevToolsProtocolMethod` est bien présent et utilisé pour `Page.createIsolatedWorld` / `Target.getTargetInfo`, mais WebView2 le restreint à la session **Page** d'un onglet (pas d'attachement global aux cibles `service_worker` des extensions).
   - Obtenir une session CDP niveau navigateur exigerait `--remote-debugging-port`, ce qui exposerait un port de débogage non authentifié localement. Le pont HTTP loopback authentifié par **jeton unique 256 bits par extension + validation stricte d'`Origin`** reste donc nettement plus sûr.

---

## 3. Extension de diagnostic MV3

Le dossier [`tools/ferrum-diag-ext/`](../tools/ferrum-diag-ext/) contient une extension MV3 complète chargeable dans Ferrum via **Extensions -> Dossier local**. Sa popup exécute 16 tests réels (ping Service Worker, `storage.local`, `tabs.query` + `cdpTargetId`, `windows.getCurrent`, `permissions`, `alarms`, `scripting.executeScript` isolé, `captureVisibleTab`, `contextMenus`, `notifications`, `bookmarks`, `history`, `downloads`, et vérifie que `identity` / `offscreen` renvoient bien une erreur explicite).

---

## 4. Protocole de tests manuels & comparaison des flags Chromium (Étape 5)

### Matrice de tests par extension

Pour chaque extension ci-dessous, vérifier ces 6 scénarios :

| Extension | Installation CWS | Popup | Icône / Badge | Page Options | Après 2 min d'inactivité (réveil SW) | Après redémarrage Ferrum |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **uBlock Origin Lite** (`ddkjiahejlhfcafbddmgiahcphecmpfh`) | [ ] | [ ] | [ ] | [ ] | [ ] | [ ] |
| **Dark Reader** (`eimadpbcbfnmbkopoojfekhnkhdbieeh`) | [ ] | [ ] | [ ] | [ ] | [ ] | [ ] |
| **Bitwarden** (`nngceckbapebfimnlniiiahkandclblb`) | [ ] | [ ] | [ ] | [ ] | [ ] | [ ] |
| **Auto Refresh Web** (`edbpnaeeioigechjfooeoocmcphdgllk`) | [ ] | [ ] | [ ] | [ ] | [ ] | [ ] |
| **Ferrum API Diagnostic** (`tools/ferrum-diag-ext`) | [ ] | [ ] | [ ] | N/A | [ ] | [ ] |

### Comparaison avec vs. sans `--max-old-space-size=256` et `--renderer-process-limit=12`

Ferrum passe actuellement `--js-flags=--max-old-space-size=256,--optimize-for-size --renderer-process-limit=12` dans `BASE_BROWSER_ARGS` ([`src/main.rs`](../src/main.rs)) et permet désormais de les désactiver à chaud pour benchmark via la variable d'environnement `FERRUM_NO_MEM_LIMITS=1` :

1. **Mesure A (par défaut)** : lancer Ferrum normalement avec 10 onglets (YouTube, Gmail, GitHub, Reddit, etc.) + uBlock Origin Lite + Dark Reader + Bitwarden. Relever la RAM totale (`msedgewebview2.exe`), la stabilité des Service Workers lourds (Bitwarden / Dark Reader) et l'absence d'OOM V8.
2. **Mesure B (`FERRUM_NO_MEM_LIMITS=1`)** : fermer Ferrum, lancer `FERRUM_NO_MEM_LIMITS=1` avec les mêmes 10 onglets et extensions. Comparer la RAM, le temps d'ouverture des popups et l'absence de crash renderer sur les pages SPA lourdes (Discord, Figma, YouTube Studio).
3. **Critère de décision** : si Bitwarden ou des pages WebAssembly/SPA atteignent 256 Mo de heap V8, augmenter `--max-old-space-size` à `512` (ou le retirer) tout en gardant `--renderer-process-limit=12`.
