(function () {
  // =========================================================================
  // CRISP VECTOR SVG ICON LIBRARY (Zero Emojis — 1.7px Stroke Fluent/Chrome)
  // =========================================================================
  const SVG_PATHS = {
    google: '<path fill="#4285F4" d="M21.8 12.2c0-.7-.1-1.4-.2-2H12v3.9h5.5c-.2 1.3-1 2.4-2.1 3.1v2.6h3.4c2-1.8 3-4.5 3-7.6z"/><path fill="#34A853" d="M12 22c2.8 0 5.1-.9 6.8-2.5l-3.4-2.6c-.9.6-2.1 1-3.4 1-2.6 0-4.9-1.8-5.7-4.2H2.8v2.7C4.5 19.7 8 22 12 22z"/><path fill="#FBBC05" d="M6.3 13.7c-.2-.6-.3-1.2-.3-1.9s.1-1.3.3-1.9V7.2H2.8C2.1 8.6 1.7 10.2 1.7 12s.4 3.4 1.1 4.8l3.5-3.1z"/><path fill="#EA4335" d="M12 5.9c1.5 0 2.9.5 3.9 1.5l2.9-2.9C17.1 2.9 14.8 2 12 2 8 2 4.5 4.3 2.8 7.6l3.5 2.7c.8-2.4 3.1-4.4 5.7-4.4z"/>',
    lock: '<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
    globe: '<circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/>',
    incognito: '<path d="M3 11h18"/><path d="M5 11l2-6h10l2 6"/><circle cx="8" cy="16" r="2.5"/><circle cx="16" cy="16" r="2.5"/><path d="M10.5 16h3"/>',
    star: '<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>',
    starFill: '<polygon fill="currentColor" points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>',
    close: '<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>',
    plus: '<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>',
    minus: '<line x1="5" y1="12" x2="19" y2="12"/>',
    reload: '<polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/>',
    search: '<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>',
    shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>',
    key: '<path d="M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4"/>',
    puzzle: '<path d="M19.4 7.9c0 .3.1.6.3.9l1.6 1.6c.5.5.7 1.1.7 1.7s-.2 1.2-.7 1.7l-1.6 1.6c-.2.2-.5.3-.8.3-.5-.1-.8-.5-1-.9a2.5 2.5 0 1 0-3.2 3.2c.4.2.8.5.9 1 0 .3-.1.6-.3.8l-1.6 1.6c-.5.5-1.1.7-1.7.7s-1.2-.2-1.7-.7l-1.6-1.6c-.2-.2-.5-.3-.9-.3-.5.1-.8.5-1 1a2.5 2.5 0 1 1-3.2-3.2c.5-.2.9-.5 1-1 0-.3-.1-.6-.3-.9L2.7 13.7c-.5-.5-.7-1.1-.7-1.7s.2-1.2.7-1.7l1.5-1.5c.2-.2.6-.4.9-.3.5.1.9.5 1.1 1a2.5 2.5 0 1 0 3.3-3.3c-.5-.2-.9-.6-1-1.1-.1-.3.1-.7.3-.9l1.5-1.5c.5-.5 1.1-.7 1.7-.7s1.2.2 1.7.7l1.6 1.6c.2.2.6.3.9.3.5-.1.8-.5 1-1a2.5 2.5 0 1 1 3.2 3.2c-.5.2-.9.5-1 1z"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>',
    history: '<circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/>',
    bookmark: '<path d="M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/>',
    settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
    newTab: '<rect x="3" y="4" width="18" height="16" rx="2"/><line x1="12" y1="9" x2="12" y2="15"/><line x1="9" y1="12" x2="15" y2="12"/>',
    newWindow: '<rect x="3" y="3" width="18" height="18" rx="2"/><line x1="3" y1="9" x2="21" y2="9"/><line x1="12" y1="12" x2="12" y2="18"/><line x1="9" y1="15" x2="15" y2="15"/>',
    detach: '<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/>',
    reopen: '<polyline points="1 4 1 10 7 10"/><path d="M3.51 15a9 9 0 1 0 2.13-9.36L1 10"/>',
    fullscreen: '<polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" y1="3" x2="14" y2="10"/><line x1="3" y1="21" x2="10" y2="14"/>',
    flame: '<path d="M12 2c.5 3.5-2.5 5.5-2.5 8.5a2.5 2.5 0 0 0 5 0c0-1.5-.8-2.6-.8-2.6C16.2 9.4 18 11.7 18 14.5a6 6 0 1 1-12 0c0-3.8 2.6-6.9 6-12.5z"/>',
    bolt: '<polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>',
    moon: '<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>',
    sun: '<circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/>',
    pin: '<line x1="12" y1="17" x2="12" y2="22"/><path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"/>',
    copy: '<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>',
    share: '<path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/>',
    print: '<polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect x="6" y="14" width="12" height="8"/>',
    book: '<path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z"/><path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z"/>',
    code: '<polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/>',
    note: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/>',
    chevron: '<polyline points="9 18 15 12 9 6"/>',
    info: '<circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/>',
    trash: '<polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/>',
    eye: '<path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/>',
    eyeOff: '<path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"/><line x1="1" y1="1" x2="23" y2="23"/>',
    edit: '<path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/>',
    folder: '<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>',
    check: '<polyline points="20 6 9 17 4 12"/>',
    video: '<rect x="2" y="5" width="15" height="14" rx="2"/><polygon points="23 7 17 12 23 17 23 7"/>',
    cookie: '<circle cx="12" cy="12" r="10"/><circle cx="8.5" cy="9.5" r="1"/><circle cx="14.5" cy="8.5" r="1"/><circle cx="15" cy="14.5" r="1"/><circle cx="9.5" cy="15" r="1"/>',
    translate: '<path d="M5 8l6 6"/><path d="M4 14l6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="M22 22l-5-10-5 10"/><path d="M14 18h6"/>',
    monitor: '<rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/>',
    zoomIn: '<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/><line x1="11" y1="8" x2="11" y2="14"/><line x1="8" y1="11" x2="14" y2="11"/>',
    upload: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/>'
  };

  // Material Symbols Rounded filled glyphs for ultra-crisp anti-aliased icons (zero pixelation!)
  const FILLED_SVG_PATHS = {
    reload: 'M480-160q-134 0-227-93t-93-227q0-134 93-227t227-93q69 0 132 28.5T720-690v-110h80v280H520v-80h168q-32-56-87.5-88T480-720q-100 0-170 70t-70 170q0 100 70 170t170 70q77 0 139-44t87-116h84q-28 106-114 173t-196 67Z',
    close: 'm256-200-56-56 224-224-224-224 56-56 224 224 224-224 56 56-224 224 224 224-56 56-224-224-224 224Z',
    plus: 'M440-440H200v-80h240v-240h80v240h240v80H520v240h-80v-240Z',
    star: 'm354-287 126-76 126 77-33-144 111-96-146-13-58-136-58 135-146 13 111 97-33 143ZM233-120l65-281L80-590l288-25 112-265 112 265 288 25-218 189 65 281-247-149-247 149Zm247-350Z',
    starFill: 'm233-120 65-281L80-590l288-25 112-265 112 265 288 25-218 189 65 281-247-149-247 149Z',
    lock: 'M240-80q-33 0-56.5-23.5T160-160v-400q0-33 23.5-56.5T240-640h40v-80q0-83 58.5-141.5T480-920q83 0 141.5 58.5T680-720v80h40q33 0 56.5 23.5T800-560v400q0 33-23.5 56.5T720-80H240Zm0-80h480v-400H240v400Zm240-120q33 0 56.5-23.5T560-360q0-33-23.5-56.5T480-440q-33 0-56.5 23.5T400-360q0 33 23.5 56.5T480-280ZM360-640h240v-80q0-50-35-85t-85-35q-50 0-85 35t-35 85v80ZM240-160v-400 400Z',
    search: 'M784-120 532-372q-30 24-69 38t-83 14q-109 0-184.5-75.5T120-580q0-109 75.5-184.5T380-840q109 0 184.5 75.5T640-580q0 44-14 83t-38 69l252 252-56 56ZM380-400q75 0 127.5-52.5T560-580q0-75-52.5-127.5T380-760q-75 0-127.5 52.5T200-580q0 75 52.5 127.5T380-400Z',
    pause: 'M560-200v-560h160v560H560Zm-320 0v-560h160v560H240Z',
    play: 'M320-200v-560l440 280-440 280Z'
  };

  function ic(name, cls = 'ic') {
    if (FILLED_SVG_PATHS[name]) {
      return `<svg class="${cls} ic-fill" viewBox="0 -960 960 960" fill="currentColor"><path d="${FILLED_SVG_PATHS[name]}"/></svg>`;
    }
    const body = SVG_PATHS[name] || SVG_PATHS.globe;
    if (name === 'google') {
      return `<svg class="${cls}" viewBox="0 0 24 24">${body}</svg>`;
    }
    return `<svg class="${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;
  }

  // =========================================================================
  // MULTI-LANGUAGE ENGINE (Auto Windows OS detection + Top 10 languages incl. Turkish!)
  // =========================================================================
  const LANG_META = {
    fr: { name: 'Français', locale: 'fr-FR' },
    en: { name: 'English', locale: 'en-US' },
    tr: { name: 'Türkçe', locale: 'tr-TR' },
    es: { name: 'Español', locale: 'es-ES' },
    de: { name: 'Deutsch', locale: 'de-DE' },
    it: { name: 'Italiano', locale: 'it-IT' },
    pt: { name: 'Português', locale: 'pt-BR' },
    nl: { name: 'Nederlands', locale: 'nl-NL' },
    ar: { name: 'العربية', locale: 'ar-SA', rtl: true },
    ru: { name: 'Русский', locale: 'ru-RU' }
  };

  const I18N = {
    fr: {
      omniPlaceholder: 'Rechercher sur Google ou saisir une URL...',
      searchBtn: 'Rechercher',
      newTab: 'Nouvel onglet',
      newWin: 'Nouvelle fenêtre',
      newIncog: 'Nouvelle fenêtre privée',
      detachTab: "Détacher l'onglet actuel",
      reopenTab: "Rouvrir l'onglet fermé",
      bookmarks: 'Favoris',
      bookmarksMenu: 'Favoris et signets',
      downloads: 'Téléchargements',
      history: 'Historique',
      passwords: 'Mots de passe',
      passwordsMenu: 'Mots de passe et saisie automatique',
      extensions: 'Extensions',
      settings: 'Paramètres',
      notes: 'Notes rapides',
      tabSearch: 'Rechercher dans les onglets',
      profileAccount: 'Profil & Compte',
      otherBookmarks: 'Dossier — Autres favoris',
      menuTitle: 'Menu Ferrum',
      setDefault: 'Définir Ferrum comme navigateur par défaut',
      ramOpt: 'Optimiser la RAM (Veille onglets)',
      gamingMode: 'Mode Jeu (0% CPU/GPU arrière-plan)',
      shield: 'Bouclier anti-pub Ferrum',
      clearData: 'Supprimer les données de navigation',
      findInPage: 'Rechercher dans la page',
      findPlaceholder: 'Rechercher dans la page...',
      share: 'Partager (Copier le lien)',
      qrCode: 'Créer un QR code pour cette page',
      translatePage: 'Traduire la page (instantané)',
      readerMode: 'Mode Lecture / Focus',
      print: 'Imprimer',
      devtools: 'Outils de développement',
      importBrowsers: 'Importer depuis Chrome / Edge / Brave',
      welcomeGuide: 'Guide de bienvenue & Points forts',
      aboutFerrum: 'À propos de Ferrum',
      quit: 'Quitter',
      savePwPrompt: 'Enregistrer le mot de passe pour',
      saveBtn: 'Enregistrer',
      neverBtn: 'Jamais',
      userPh: 'Identifiant / Email',
      passPh: 'Mot de passe',
      privateBadge: 'Privé',
      privateTitle: 'Navigation Privée',
      privateDesc: 'Ton historique et tes cookies ne sont pas enregistrés dans cette fenêtre.',
      greetNight: 'Bonne nuit', greetMorning: 'Bonjour', greetAfternoon: 'Bon après-midi', greetEvening: 'Bonsoir',
      stAppearance: 'Apparence & Langue', stGoogle: 'Recherche Google', stImport: 'Importer des données',
      stPerf: 'Performances & RAM', stPrivacy: 'Confidentialité', stStartup: 'Démarrage & Fichiers', stShortcuts: 'Raccourcis',
      langTitle: 'Langue de Ferrum (Détection Windows)',
      langDesc: 'Détecte automatiquement la langue de ton Windows ou choisis ta langue préférée.',
      langAuto: 'Automatique (Windows',
      themeSection: 'Thème & Interface',
      themeLabel: 'Thème du navigateur',
      themeLight: 'Clair', themeDark: 'Sombre', themeMidnight: 'Minuit', themeOcean: 'Océan',
      fastBootTitle: 'Démarrage instantané (~25 ms, mode veille ultra-léger)',
      fastBootDesc: "À la fermeture, libère tous tes onglets et garde Ferrum en veille à 0 % CPU / 0 % GPU pour qu'il s'affiche instantanément au clic suivant.",
      activeTag: 'ACTIF', fastTag: 'Rapide', oneClick: '1 clic'
    },
    en: {
      omniPlaceholder: 'Search Google or type a URL...',
      searchBtn: 'Search',
      newTab: 'New tab',
      newWin: 'New window',
      newIncog: 'New private window',
      detachTab: 'Detach current tab',
      reopenTab: 'Reopen closed tab',
      bookmarks: 'Bookmarks',
      bookmarksMenu: 'Bookmarks & Favorites',
      downloads: 'Downloads',
      history: 'History',
      passwords: 'Passwords',
      passwordsMenu: 'Passwords & Autofill',
      extensions: 'Extensions',
      settings: 'Settings',
      notes: 'Quick Notes',
      tabSearch: 'Search tabs',
      profileAccount: 'Profile & Account',
      otherBookmarks: 'Folder — More bookmarks',
      menuTitle: 'Ferrum Menu',
      setDefault: 'Set Ferrum as default browser',
      ramOpt: 'Optimize RAM (Sleep idle tabs)',
      gamingMode: 'Gaming Mode (0% background CPU/GPU)',
      shield: 'Ferrum Ad-Block Shield',
      clearData: 'Clear browsing data',
      findInPage: 'Find in page',
      findPlaceholder: 'Find in page...',
      share: 'Share (Copy link)',
      qrCode: 'Create QR code for this page',
      translatePage: 'Translate page (instant)',
      readerMode: 'Reader / Focus Mode',
      print: 'Print',
      devtools: 'Developer Tools',
      importBrowsers: 'Import from Chrome / Edge / Brave',
      welcomeGuide: 'Welcome Guide & Highlights',
      aboutFerrum: 'About Ferrum',
      quit: 'Quit',
      savePwPrompt: 'Save password for',
      saveBtn: 'Save',
      neverBtn: 'Never',
      userPh: 'Username / Email',
      passPh: 'Password',
      privateBadge: 'Private',
      privateTitle: 'Private Browsing',
      privateDesc: 'Your history and cookies are not saved in this window.',
      greetNight: 'Good night', greetMorning: 'Good morning', greetAfternoon: 'Good afternoon', greetEvening: 'Good evening',
      stAppearance: 'Appearance & Language', stGoogle: 'Google Search', stImport: 'Import Data',
      stPerf: 'Performance & RAM', stPrivacy: 'Privacy', stStartup: 'Startup & Files', stShortcuts: 'Shortcuts',
      langTitle: 'Ferrum Language (Windows Auto-Detect)',
      langDesc: 'Automatically matches your Windows language or pick any language below.',
      langAuto: 'Automatic (Windows',
      themeSection: 'Theme & Interface',
      themeLabel: 'Browser theme',
      themeLight: 'Light', themeDark: 'Dark', themeMidnight: 'Midnight', themeOcean: 'Ocean',
      fastBootTitle: 'Instant Startup (~25 ms, ultra-light standby)',
      fastBootDesc: 'On close, frees all tabs and keeps Ferrum at 0% CPU / 0% GPU standby so it opens instantaneously on next click.',
      activeTag: 'ON', fastTag: 'Fast', oneClick: '1-click'
    },
    tr: {
      omniPlaceholder: "Google'da ara veya bir URL yaz...",
      searchBtn: 'Ara',
      newTab: 'Yeni sekme',
      newWin: 'Yeni pencere',
      newIncog: 'Yeni gizli pencere',
      detachTab: 'Sekmeyi yeni pencereye ayır',
      reopenTab: 'Kapatılan sekmeyi yeniden aç',
      bookmarks: 'Yer İmleri',
      bookmarksMenu: 'Yer İmleri ve Sık Kullanılanlar',
      downloads: 'İndirilenler',
      history: 'Geçmiş',
      passwords: 'Şifreler',
      passwordsMenu: 'Şifreler ve Otomatik Doldurma',
      extensions: 'Uzantılar',
      settings: 'Ayarlar',
      notes: 'Hızlı Notlar',
      tabSearch: 'Sekmelerde ara',
      profileAccount: 'Profil ve Hesap',
      otherBookmarks: 'Klasör — Diğer yer imleri',
      menuTitle: 'Ferrum Menüsü',
      setDefault: 'Ferrum’u varsayılan tarayıcı yap',
      ramOpt: 'RAM Optimize Et (Sekmeleri uyut)',
      gamingMode: 'Oyun Modu (Arka planda %0 CPU/GPU)',
      shield: 'Ferrum Reklam Engelleyici',
      clearData: 'Tarama verilerini temizle',
      findInPage: 'Sayfada bul',
      findPlaceholder: 'Sayfada ara...',
      share: 'Paylaş (Bağlantıyı kopyala)',
      qrCode: 'Bu sayfa için QR kod oluştur',
      translatePage: 'Sayfayı çevir (anında)',
      readerMode: 'Okuma / Odak Modu',
      print: 'Yazdır',
      devtools: 'Geliştirici Araçları',
      importBrowsers: 'Chrome / Edge / Brave’den içe aktar',
      welcomeGuide: 'Hoş Geldiniz Rehberi',
      aboutFerrum: 'Ferrum Hakkında',
      quit: 'Çıkış',
      savePwPrompt: 'Şifre kaydedilsin mi:',
      saveBtn: 'Kaydet',
      neverBtn: 'Asla',
      userPh: 'Kullanıcı adı / E-posta',
      passPh: 'Şifre',
      privateBadge: 'Gizli',
      privateTitle: 'Gizli Gezinme',
      privateDesc: 'Bu pencerede geçmişin ve çerezlerin kaydedilmez.',
      greetNight: 'İyi geceler', greetMorning: 'Günaydın', greetAfternoon: 'İyi günler', greetEvening: 'İyi akşamlar',
      stAppearance: 'Görünüm ve Dil', stGoogle: 'Google Arama', stImport: 'Veri İçe Aktar',
      stPerf: 'Performans ve RAM', stPrivacy: 'Gizlilik', stStartup: 'Başlangıç ve Dosyalar', stShortcuts: 'Kısayollar',
      langTitle: 'Ferrum Dili (Windows Otomatik Algılama)',
      langDesc: 'Windows dilini otomatik algılar veya istediğin dili anında seçebilirsin.',
      langAuto: 'Otomatik (Windows',
      themeSection: 'Tema ve Arayüz',
      themeLabel: 'Tarayıcı teması',
      themeLight: 'Açık', themeDark: 'Koyu', themeMidnight: 'Gece', themeOcean: 'Okyanus',
      fastBootTitle: 'Anında Açılış (~25 ms, ultra hafif bekleme)',
      fastBootDesc: 'Kapatıldığında tüm sekmeleri boşaltır, %0 CPU / %0 GPU ile bekler ve sonraki tıklamada anında açılır.',
      activeTag: 'AKTİF', fastTag: 'Hızlı', oneClick: 'Tek tık'
    },
    es: {
      omniPlaceholder: 'Buscar en Google o escribir una URL...',
      searchBtn: 'Buscar', newTab: 'Nueva pestaña', newWin: 'Nueva ventana', newIncog: 'Nueva ventana privada',
      detachTab: 'Desacoplar pestaña', reopenTab: 'Reabrir pestaña cerrada',
      bookmarks: 'Marcadores', bookmarksMenu: 'Marcadores y favoritos', downloads: 'Descargas', history: 'Historial',
      passwords: 'Contraseñas', passwordsMenu: 'Contraseñas y autocompletado', extensions: 'Extensiones',
      settings: 'Configuración', notes: 'Notas rápidas', tabSearch: 'Buscar pestañas', profileAccount: 'Perfil y Cuenta',
      otherBookmarks: 'Carpeta — Más marcadores', menuTitle: 'Menú Ferrum',
      setDefault: 'Establecer Ferrum como predeterminado', ramOpt: 'Optimizar RAM (Suspender pestañas)',
      gamingMode: 'Modo Juego (0% CPU/GPU en segundo plano)', shield: 'Escudo Anti-Anuncios Ferrum',
      clearData: 'Borrar datos de navegación', findInPage: 'Buscar en la página', findPlaceholder: 'Buscar en la página...',
      share: 'Compartir (Copiar enlace)', qrCode: 'Crear código QR', translatePage: 'Traducir página (instantáneo)',
      readerMode: 'Modo Lectura', print: 'Imprimir', devtools: 'Herramientas de desarrollo',
      importBrowsers: 'Importar desde Chrome / Edge / Brave', welcomeGuide: 'Guía de bienvenida', aboutFerrum: 'Acerca de Ferrum', quit: 'Salir',
      savePwPrompt: '¿Guardar contraseña para', saveBtn: 'Guardar', neverBtn: 'Nunca', userPh: 'Usuario / Correo', passPh: 'Contraseña',
      privateBadge: 'Privado', privateTitle: 'Navegación Privada', privateDesc: 'Tu historial y cookies no se guardan en esta ventana.',
      greetNight: 'Buenas noches', greetMorning: 'Buenos días', greetAfternoon: 'Buenas tardes', greetEvening: 'Buenas noches',
      stAppearance: 'Apariencia e Idioma', stGoogle: 'Búsqueda Google', stImport: 'Importar datos',
      stPerf: 'Rendimiento y RAM', stPrivacy: 'Privacidad', stStartup: 'Inicio y Archivos', stShortcuts: 'Atajos',
      langTitle: 'Idioma de Ferrum (Detección Windows)', langDesc: 'Detecta automáticamente el idioma de Windows o elige uno.',
      langAuto: 'Automático (Windows', themeSection: 'Tema e Interfaz', themeLabel: 'Tema del navegador',
      themeLight: 'Claro', themeDark: 'Oscuro', themeMidnight: 'Medianoche', themeOcean: 'Océano',
      fastBootTitle: 'Inicio instantáneo (~25 ms)', fastBootDesc: 'Al cerrar libera las pestañas y espera con 0% CPU / 0% GPU para abrirse al instante.',
      activeTag: 'ACTIVO', fastTag: 'Rápido', oneClick: '1 clic'
    },
    de: {
      omniPlaceholder: 'Mit Google suchen oder URL eingeben...',
      searchBtn: 'Suchen', newTab: 'Neuer Tab', newWin: 'Neues Fenster', newIncog: 'Neues privates Fenster',
      detachTab: 'Tab lösen', reopenTab: 'Geschlossenen Tab öffnen',
      bookmarks: 'Lesezeichen', bookmarksMenu: 'Lesezeichen & Favoriten', downloads: 'Downloads', history: 'Verlauf',
      passwords: 'Passwörter', passwordsMenu: 'Passwörter & AutoFill', extensions: 'Erweiterungen',
      settings: 'Einstellungen', notes: 'Schnellnotizen', tabSearch: 'Tabs durchsuchen', profileAccount: 'Profil & Konto',
      otherBookmarks: 'Ordner — Weitere Lesezeichen', menuTitle: 'Ferrum-Menü',
      setDefault: 'Ferrum als Standardbrowser festlegen', ramOpt: 'RAM optimieren (Tabs schlafen)',
      gamingMode: 'Gaming-Modus (0% CPU/GPU im Hintergrund)', shield: 'Ferrum Werbeblocker',
      clearData: 'Browserdaten löschen', findInPage: 'Auf Seite suchen', findPlaceholder: 'Auf Seite suchen...',
      share: 'Teilen (Link kopieren)', qrCode: 'QR-Code erstellen', translatePage: 'Seite übersetzen (sofort)',
      readerMode: 'Lesemodus', print: 'Drucken', devtools: 'Entwicklertools',
      importBrowsers: 'Aus Chrome / Edge / Brave importieren', welcomeGuide: 'Willkommensguide', aboutFerrum: 'Über Ferrum', quit: 'Beenden',
      savePwPrompt: 'Passwort speichern für', saveBtn: 'Speichern', neverBtn: 'Nie', userPh: 'Benutzername / E-Mail', passPh: 'Passwort',
      privateBadge: 'Privat', privateTitle: 'Privates Surfen', privateDesc: 'Verlauf und Cookies werden in diesem Fenster nicht gespeichert.',
      greetNight: 'Gute Nacht', greetMorning: 'Guten Morgen', greetAfternoon: 'Guten Tag', greetEvening: 'Guten Abend',
      stAppearance: 'Design & Sprache', stGoogle: 'Google-Suche', stImport: 'Daten importieren',
      stPerf: 'Leistung & RAM', stPrivacy: 'Datenschutz', stStartup: 'Start & Dateien', stShortcuts: 'Tastenkürzel',
      langTitle: 'Ferrum-Sprache (Windows-Erkennung)', langDesc: 'Erkennt automatisch deine Windows-Sprache oder wähle manuell.',
      langAuto: 'Automatisch (Windows', themeSection: 'Design & Oberfläche', themeLabel: 'Browser-Design',
      themeLight: 'Hell', themeDark: 'Dunkel', themeMidnight: 'Mitternacht', themeOcean: 'Ozean',
      fastBootTitle: 'Sofortstart (~25 ms)', fastBootDesc: 'Schließt alle Tabs beim Beenden und startet beim nächsten Klick sofort (0% CPU/GPU).',
      activeTag: 'AN', fastTag: 'Schnell', oneClick: '1-Klick'
    },
    it: {
      omniPlaceholder: 'Cerca su Google o inserisci un URL...',
      searchBtn: 'Cerca', newTab: 'Nuova scheda', newWin: 'Nuova finestra', newIncog: 'Nuova finestra privata',
      detachTab: 'Stacca scheda', reopenTab: 'Riapri scheda chiusa',
      bookmarks: 'Preferiti', bookmarksMenu: 'Preferiti e segnalibri', downloads: 'Download', history: 'Cronologia',
      passwords: 'Password', passwordsMenu: 'Password e compilazione automatica', extensions: 'Estensioni',
      settings: 'Impostazioni', notes: 'Note rapide', tabSearch: 'Cerca schede', profileAccount: 'Profilo e Account',
      otherBookmarks: 'Cartella — Altri preferiti', menuTitle: 'Menu Ferrum',
      setDefault: 'Imposta Ferrum come predefinito', ramOpt: 'Ottimizza RAM', gamingMode: 'Modalità Gioco (0% CPU/GPU)',
      shield: 'Scudo Anti-Pubblicità Ferrum', clearData: 'Cancella dati di navigazione', findInPage: 'Trova nella pagina',
      findPlaceholder: 'Trova nella pagina...', share: 'Condividi (Copia link)', qrCode: 'Crea codice QR',
      translatePage: 'Traduci pagina (istantaneo)', readerMode: 'Modalità Lettura', print: 'Stampa', devtools: 'Strumenti sviluppatori',
      importBrowsers: 'Importa da Chrome / Edge / Brave', welcomeGuide: 'Guida di benvenuto', aboutFerrum: 'Info su Ferrum', quit: 'Esci',
      savePwPrompt: 'Salvare la password per', saveBtn: 'Salva', neverBtn: 'Mai', userPh: 'Utente / Email', passPh: 'Password',
      privateBadge: 'Privato', privateTitle: 'Navigazione Privata', privateDesc: 'Cronologia e cookie non vengono salvati.',
      greetNight: 'Buonanotte', greetMorning: 'Buongiorno', greetAfternoon: 'Buon pomeriggio', greetEvening: 'Buonasera',
      stAppearance: 'Aspetto e Lingua', stGoogle: 'Ricerca Google', stImport: 'Importa dati',
      stPerf: 'Prestazioni e RAM', stPrivacy: 'Privacy', stStartup: 'Avvio e File', stShortcuts: 'Scorciatoie',
      langTitle: 'Lingua di Ferrum (Rilevamento Windows)', langDesc: 'Rileva automaticamente la lingua di Windows o sceglila.',
      langAuto: 'Automatico (Windows', themeSection: 'Tema e Interfaccia', themeLabel: 'Tema browser',
      themeLight: 'Chiaro', themeDark: 'Scuro', themeMidnight: 'Mezzanotte', themeOcean: 'Oceano',
      fastBootTitle: 'Avvio istantaneo (~25 ms)', fastBootDesc: 'Alla chiusura libera le schede e rimane a 0% CPU/GPU per riaprirsi all’istante.',
      activeTag: 'ATTIVO', fastTag: 'Veloce', oneClick: '1 clic'
    },
    pt: {
      omniPlaceholder: 'Pesquisar no Google ou digitar um URL...',
      searchBtn: 'Pesquisar', newTab: 'Nova aba', newWin: 'Nova janela', newIncog: 'Nova janela privada',
      detachTab: 'Destacar aba', reopenTab: 'Reabrir aba fechada',
      bookmarks: 'Favoritos', bookmarksMenu: 'Favoritos e marcadores', downloads: 'Downloads', history: 'Histórico',
      passwords: 'Senhas', passwordsMenu: 'Senhas e preenchimento automático', extensions: 'Extensões',
      settings: 'Configurações', notes: 'Notas rápidas', tabSearch: 'Pesquisar abas', profileAccount: 'Perfil e Conta',
      otherBookmarks: 'Pasta — Mais favoritos', menuTitle: 'Menu Ferrum',
      setDefault: 'Definir Ferrum como padrão', ramOpt: 'Otimizar RAM', gamingMode: 'Modo Jogo (0% CPU/GPU)',
      shield: 'Bloqueador de anúncios Ferrum', clearData: 'Limpar dados de navegação', findInPage: 'Localizar na página',
      findPlaceholder: 'Localizar na página...', share: 'Compartilhar (Copiar link)', qrCode: 'Criar QR code',
      translatePage: 'Traduzir página (instantâneo)', readerMode: 'Modo Leitura', print: 'Imprimir', devtools: 'Ferramentas de dev',
      importBrowsers: 'Importar do Chrome / Edge / Brave', welcomeGuide: 'Guia de boas-vindas', aboutFerrum: 'Sobre o Ferrum', quit: 'Sair',
      savePwPrompt: 'Salvar senha para', saveBtn: 'Salvar', neverBtn: 'Nunca', userPh: 'Usuário / E-mail', passPh: 'Senha',
      privateBadge: 'Privado', privateTitle: 'Navegação Privada', privateDesc: 'Seu histórico e cookies não são salvos.',
      greetNight: 'Boa noite', greetMorning: 'Bom dia', greetAfternoon: 'Boa tarde', greetEvening: 'Boa noite',
      stAppearance: 'Aparência e Idioma', stGoogle: 'Pesquisa Google', stImport: 'Importar dados',
      stPerf: 'Desempenho e RAM', stPrivacy: 'Privacidade', stStartup: 'Inicialização', stShortcuts: 'Atalhos',
      langTitle: 'Idioma do Ferrum (Detecção Windows)', langDesc: 'Detecta automaticamente o idioma do Windows ou escolha outro.',
      langAuto: 'Automático (Windows', themeSection: 'Tema e Interface', themeLabel: 'Tema do navegador',
      themeLight: 'Claro', themeDark: 'Escuro', themeMidnight: 'Meia-noite', themeOcean: 'Oceano',
      fastBootTitle: 'Início instantâneo (~25 ms)', fastBootDesc: 'Libera todas as abas ao fechar e reabre instantaneamente com 0% CPU/GPU.',
      activeTag: 'ATIVO', fastTag: 'Rápido', oneClick: '1 clique'
    },
    nl: {
      omniPlaceholder: 'Zoek op Google of typ een URL...',
      searchBtn: 'Zoeken', newTab: 'Nieuw tabblad', newWin: 'Nieuw venster', newIncog: 'Nieuw privévenster',
      detachTab: 'Tabblad losmaken', reopenTab: 'Gesloten tabblad heropenen',
      bookmarks: 'Bladwijzers', bookmarksMenu: 'Bladwijzers & favorieten', downloads: 'Downloads', history: 'Geschiedenis',
      passwords: 'Wachtwoorden', passwordsMenu: 'Wachtwoorden & automatisch invullen', extensions: 'Extensies',
      settings: 'Instellingen', notes: 'Snelle notities', tabSearch: 'Tabbladen zoeken', profileAccount: 'Profiel & Account',
      otherBookmarks: 'Map — Meer bladwijzers', menuTitle: 'Ferrum Menu',
      setDefault: 'Ferrum als standaard instellen', ramOpt: 'RAM optimaliseren', gamingMode: 'Gamemodus (0% CPU/GPU)',
      shield: 'Ferrum Ad-Block Schild', clearData: 'Browsegegevens wissen', findInPage: 'Zoeken op pagina',
      findPlaceholder: 'Zoeken op pagina...', share: 'Delen (Link kopiëren)', qrCode: 'QR-code maken',
      translatePage: 'Pagina vertalen (direct)', readerMode: 'Leesmodus', print: 'Afdrukken', devtools: 'Ontwikkelaarstools',
      importBrowsers: 'Importeren uit Chrome / Edge / Brave', welcomeGuide: 'Welkomstgids', aboutFerrum: 'Over Ferrum', quit: 'Afsluiten',
      savePwPrompt: 'Wachtwoord opslaan voor', saveBtn: 'Opslaan', neverBtn: 'Nooit', userPh: 'Gebruikersnaam / E-mail', passPh: 'Wachtwoord',
      privateBadge: 'Privé', privateTitle: 'Privénavigatie', privateDesc: 'Geschiedenis en cookies worden niet opgeslagen.',
      greetNight: 'Goedenacht', greetMorning: 'Goedemorgen', greetAfternoon: 'Goedemiddag', greetEvening: 'Goedenavond',
      stAppearance: 'Uiterlijk & Taal', stGoogle: 'Google Zoeken', stImport: 'Gegevens importeren',
      stPerf: 'Prestaties & RAM', stPrivacy: 'Privacy', stStartup: 'Opstarten', stShortcuts: 'Sneltoetsen',
      langTitle: 'Ferrum-taal (Windows-detectie)', langDesc: 'Detecteert automatisch je Windows-taal of kies zelf.',
      langAuto: 'Automatisch (Windows', themeSection: 'Thema & Interface', themeLabel: 'Browserthema',
      themeLight: 'Licht', themeDark: 'Donker', themeMidnight: 'Middernacht', themeOcean: 'Oceaan',
      fastBootTitle: 'Direct opstarten (~25 ms)', fastBootDesc: 'Sluit tabbladen bij afsluiten en heropent direct met 0% CPU/GPU.',
      activeTag: 'AAN', fastTag: 'Snel', oneClick: '1 klik'
    },
    ar: {
      omniPlaceholder: 'ابحث في Google أو أدخل رابطاً...',
      searchBtn: 'بحث', newTab: 'لسان جديد', newWin: 'نافذة جديدة', newIncog: 'نافذة خاصة جديدة',
      detachTab: 'فصل اللسان الحالي', reopenTab: 'إعادة فتح اللسان المغلق',
      bookmarks: 'المفضلة', bookmarksMenu: 'المفضلة والإشارات', downloads: 'التنزيلات', history: 'السجل',
      passwords: 'كلمات المرور', passwordsMenu: 'كلمات المرور والملء التلقائي', extensions: 'الإضافات',
      settings: 'الإعدادات', notes: 'ملاحظات سريعة', tabSearch: 'البحث في الألسنة', profileAccount: 'الملف الشخصي',
      otherBookmarks: 'مجلد — المزيد من المفضلة', menuTitle: 'قائمة Ferrum',
      setDefault: 'تعيين Ferrum كمتصفح افتراضي', ramOpt: 'تحسين الذاكرة', gamingMode: 'وضع الألعاب (0% معالج)',
      shield: 'درع حظر الإعلانات Ferrum', clearData: 'مسح بيانات التصفح', findInPage: 'البحث في الصفحة',
      findPlaceholder: 'البحث في الصفحة...', share: 'مشاركة (نسخ الرابط)', qrCode: 'إنشاء رمز QR',
      translatePage: 'ترجمة الصفحة (فوري)', readerMode: 'وضع القراءة', print: 'طباعة', devtools: 'أدوات المطور',
      importBrowsers: 'استيراد من Chrome / Edge / Brave', welcomeGuide: 'دليل الترحيب', aboutFerrum: 'حول Ferrum', quit: 'إنهاء',
      savePwPrompt: 'حفظ كلمة المرور لـ', saveBtn: 'حفظ', neverBtn: 'أبداً', userPh: 'اسم المستخدم / البريد', passPh: 'كلمة المرور',
      privateBadge: 'خاص', privateTitle: 'تصفح خاص', privateDesc: 'لا يتم حفظ السجل أو ملفات تعريف الارتباط.',
      greetNight: 'تصبح على خير', greetMorning: 'صباح الخير', greetAfternoon: 'مساء الخير', greetEvening: 'مساء الخير',
      stAppearance: 'المظهر واللغة', stGoogle: 'بحث Google', stImport: 'استيراد البيانات',
      stPerf: 'الأداء والذاكرة', stPrivacy: 'الخصوصية', stStartup: 'بدء التشغيل', stShortcuts: 'الاختصارات',
      langTitle: 'لغة Ferrum (كشف تلقائي من Windows)', langDesc: 'يكتشف لغة نظام Windows تلقائياً أو اختر لغتك.',
      langAuto: 'تلقائي (Windows', themeSection: 'السمة والواجهة', themeLabel: 'سمة المتصفح',
      themeLight: 'فاتح', themeDark: 'داكن', themeMidnight: 'منتصف الليل', themeOcean: 'محيط',
      fastBootTitle: 'تشغيل فوري (~25 مللي ثانية)', fastBootDesc: 'يحرر الألسنة عند الإغلاق ويعيد الفتح فوراً بدون استهلاك معالج.',
      activeTag: 'مفعل', fastTag: 'سريع', oneClick: 'نقرة واحدة'
    },
    ru: {
      omniPlaceholder: 'Поиск в Google или введите URL...',
      searchBtn: 'Найти', newTab: 'Новая вкладка', newWin: 'Новое окно', newIncog: 'Новое приватное окно',
      detachTab: 'Открепить вкладку', reopenTab: 'Открыть закрытую вкладку',
      bookmarks: 'Закладки', bookmarksMenu: 'Закладки и избранное', downloads: 'Загрузки', history: 'История',
      passwords: 'Пароли', passwordsMenu: 'Пароли и автозаполнение', extensions: 'Расширения',
      settings: 'Настройки', notes: 'Быстрые заметки', tabSearch: 'Поиск по вкладкам', profileAccount: 'Профиль и аккаунт',
      otherBookmarks: 'Папка — Другие закладки', menuTitle: 'Меню Ferrum',
      setDefault: 'Сделать Ferrum браузером по умолчанию', ramOpt: 'Оптимизировать RAM', gamingMode: 'Игровой режим (0% CPU/GPU)',
      shield: 'Блокировщик рекламы Ferrum', clearData: 'Очистить данные браузера', findInPage: 'Найти на странице',
      findPlaceholder: 'Найти на странице...', share: 'Поделиться (Копировать ссылку)', qrCode: 'Создать QR-код',
      translatePage: 'Перевести страницу (мгновенно)', readerMode: 'Режим чтения', print: 'Печать', devtools: 'Инструменты разработчика',
      importBrowsers: 'Импорт из Chrome / Edge / Brave', welcomeGuide: 'Руководство', aboutFerrum: 'О Ferrum', quit: 'Выход',
      savePwPrompt: 'Сохранить пароль для', saveBtn: 'Сохранить', neverBtn: 'Никогда', userPh: 'Логин / Email', passPh: 'Пароль',
      privateBadge: 'Приватно', privateTitle: 'Приватный просмотр', privateDesc: 'История и файлы cookie не сохраняются.',
      greetNight: 'Доброй ночи', greetMorning: 'Доброе утро', greetAfternoon: 'Добрый день', greetEvening: 'Добрый вечер',
      stAppearance: 'Внешний вид и язык', stGoogle: 'Поиск Google', stImport: 'Импорт данных',
      stPerf: 'Производительность', stPrivacy: 'Конфиденциальность', stStartup: 'Запуск и файлы', stShortcuts: 'Горячие клавиши',
      langTitle: 'Язык Ferrum (Автоопределение Windows)', langDesc: 'Автоматически определяет язык Windows или выберите вручную.',
      langAuto: 'Авто (Windows', themeSection: 'Тема и интерфейс', themeLabel: 'Тема браузера',
      themeLight: 'Светлая', themeDark: 'Тёмная', themeMidnight: 'Полночь', themeOcean: 'Океан',
      fastBootTitle: 'Мгновенный запуск (~25 мс)', fastBootDesc: 'Освобождает вкладки при закрытии и мгновенно открывается (0% CPU/GPU).',
      activeTag: 'ВКЛ', fastTag: 'Быстро', oneClick: '1 клик'
    }
  };

  function uiLang() {
    const raw = (state && state.resolved_ui_language)
      || (state && state.config && state.config.ui_language && state.config.ui_language !== 'auto' ? state.config.ui_language : '')
      || (state && state.detected_os_language)
      || 'fr';
    return I18N[raw] ? raw : 'en';
  }
  function t(key) {
    const lang = uiLang();
    return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || I18N.fr[key] || key;
  }

  let lastAppliedLang = '';
  function applyStaticI18n() {
    const lang = uiLang();
    if (lang === lastAppliedLang) return;
    lastAppliedLang = lang;
    document.documentElement.lang = lang;
    document.documentElement.dir = (LANG_META[lang] && LANG_META[lang].rtl) ? 'rtl' : 'ltr';
    const omni = document.getElementById('omnibox-input');
    if (omni) omni.placeholder = t('omniPlaceholder');
    const findInp = document.getElementById('find-input');
    if (findInp) findInp.placeholder = t('findPlaceholder');
    const spSave = document.getElementById('sp-save');
    if (spSave) spSave.textContent = t('saveBtn');
    const spNever = document.getElementById('sp-never');
    if (spNever) spNever.textContent = t('neverBtn');
    const spUser = document.getElementById('sp-username');
    if (spUser) spUser.placeholder = t('userPh');
    const spPass = document.getElementById('sp-password');
    if (spPass) spPass.placeholder = t('passPh');
    const spTitle = document.querySelector('#save-password-bar .sp-title');
    if (spTitle) {
      const dom = document.getElementById('sp-domain')?.textContent || '';
      spTitle.innerHTML = `${ic('key', 'ic')} ${esc(t('savePwPrompt'))} <strong id="sp-domain">${esc(dom)}</strong> ?`;
    }
    const trBtn = document.getElementById('btn-translate');
    if (trBtn) trBtn.title = `${t('translatePage')} (Alt+T)`;
    const ntBtn = document.getElementById('btn-new-tab');
    if (ntBtn) ntBtn.title = `${t('newTab')} (Ctrl+T)`;
    const tsBtn = document.getElementById('btn-tab-search');
    if (tsBtn) tsBtn.title = `${t('tabSearch')} (Ctrl+Maj+A)`;
  }

  // =========================================================================
  // STATE & IPC BRIDGE
  // =========================================================================
  let state = {
    tabs: [],
    active_tab_id: 0,
    config: {
      theme: 'dark',
      show_bookmarks_bar: true,
      adblock_enabled: true,
      block_popups: false,
      memory_saver_minutes: 5,
      google_safe_search: false,
      google_language: 'fr',
      google_suggestions: true,
      offer_save_passwords: true,
      auto_fill_passwords: true,
      startup_mode: 'newtab',
      startup_url: 'https://www.google.com',
      default_zoom: 1.0,
      download_dir: '',
      total_ads_blocked: 0
    },
    bookmarks: [],
    history: [],
    downloads: [],
    shortcuts: [],
    quick_notes: '',
    extensions: [],
    ext_badges: {},
    active_popup_ext_id: null,
    credentials: [],
    never_save: [],
    current_site_creds: [],
    vault_locked: false,
    vault_has_master: false,
    ads_blocked_tab: 0,
    closed_tabs: [],
    closed_tabs_count: 0,
    sleeping_tabs_count: 0,
    is_fullscreen: false,
    detected_browsers: [],
    profiles: [],
    active_profile_id: 'default',
    active_profile: null,
    favicon_cache: {},
    update: {
      current_version: '2.2.2',
      repo_url: 'https://github.com/Sil-FK/ferrum',
      status: 'idle',
      available: null,
      bytes_downloaded: 0,
      total_bytes: 0,
      speed_bps: 0,
      error: '',
      dismissed_version: ''
    }
  };

  let welcomeStep = 0;
  let lastImportSummary = null;
  let overflowBookmarks = [];
  let dlReadyUnseen = false;
  let dlFilter = 'all';
  let dlSearchQuery = '';

  let activeSidePanel = null;
  let activeExtCardId = null;
  let contextTabId = null;
  let suggestions = [];
  let selectedSugIndex = -1;
  let pendingSaveCred = null;
  let findVisible = false;
  let settingsTab = 'appearance';
  let revealedCredIds = new Set();
  let lastGeneratedPw = '';
  let omniboxTimer = null;
  let notesSaveTimer = null;
  let lastLayoutSent = { top: -1, side: -1 };
  let lastViewportKey = '';

  // Drag-to-detach & Drag-to-reorder tab state + Bookmark FLIP drag state + Folder->Bar drag state
  let dragTabState = null;
  let dragBmState = null;
  let dragFolderBmState = null;

  function ipc(cmd, payload = {}) {
    try {
      window.ipc.postMessage(JSON.stringify({ cmd, ...payload }));
    } catch (e) {
      console.error('IPC error:', e);
    }
  }

  function esc(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  const isVhostUi = (window.location.protocol === 'https:' && window.location.hostname === 'ferrum.ui');
  const requestedFavHosts = new Set();

  function faviconHostOf(rawUrl) {
    try {
      const u = new URL(rawUrl);
      if (u.protocol === 'http:' || u.protocol === 'https:') {
        return (u.hostname || '').toLowerCase();
      }
    } catch (_) {}
    return '';
  }

  function faviconUrl(rawUrl) {
    const host = faviconHostOf(rawUrl);
    if (!host) return '';
    if (isVhostUi && state.favicon_cache && state.favicon_cache[host]) {
      return state.favicon_cache[host];
    }
    if (!requestedFavHosts.has(host)) {
      requestedFavHosts.add(host);
      ipc('cache_favicon', { host });
    }
    return 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(host) + '&sz=64';
  }

  function favMonogramColor(host) {
    const palette = ['#1a73e8', '#d93025', '#188038', '#e37400', '#9334e6', '#007b83', '#c5221f', '#3c4043'];
    let h = 0;
    for (let i = 0; i < host.length; i++) h = ((h * 31) + host.charCodeAt(i)) >>> 0;
    return palette[h % palette.length];
  }

  function faviconImgHtml(rawUrl, label, sizePx = 14, extraStyle = '') {
    const host = faviconHostOf(rawUrl);
    if (!host) return '';
    const src = faviconUrl(rawUrl);
    const stage = (isVhostUi && src.startsWith('favicons/')) ? 0 : 1;
    const rawLbl = String(label || host.replace(/^www\./, '') || '?').trim();
    const letter = (rawLbl[0] || '?').toUpperCase();
    return `<img src="${esc(src)}" draggable="false" referrerpolicy="no-referrer" data-fav-host="${esc(host)}" data-fav-stage="${stage}" data-fav-label="${esc(letter)}" data-fav-size="${sizePx}"${extraStyle ? ` data-fav-style="${esc(extraStyle)}" style="${extraStyle}"` : ''} onerror="window.__ferrumFavErr(this)" />`;
  }

  window.__ferrumFavErr = function (img) {
    if (!img || !img.dataset) return;
    const host = img.dataset.favHost || '';
    const stage = parseInt(img.dataset.favStage || '1', 10);
    if (!host) {
      img.style.display = 'none';
      return;
    }
    if (!requestedFavHosts.has(host)) {
      requestedFavHosts.add(host);
      ipc('cache_favicon', { host });
    }
    if (stage < 1) {
      img.dataset.favStage = '1';
      img.src = 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(host) + '&sz=64';
      return;
    }
    if (stage === 1) {
      img.dataset.favStage = '2';
      img.src = 'https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico';
      return;
    }
    if (stage === 2) {
      img.dataset.favStage = '3';
      img.src = 'https://' + host + '/favicon.ico';
      return;
    }
    const sz = parseInt(img.dataset.favSize || '14', 10) || 14;
    const letter = img.dataset.favLabel || host[0].toUpperCase();
    const badge = document.createElement('span');
    badge.className = 'fav-monogram';
    badge.dataset.favHost = host;
    badge.dataset.favSize = String(sz);
    badge.dataset.favLabel = letter;
    if (img.dataset.favStyle) badge.dataset.favStyle = img.dataset.favStyle;
    badge.style.width = sz + 'px';
    badge.style.height = sz + 'px';
    badge.style.fontSize = Math.max(8, Math.round(sz * 0.62)) + 'px';
    badge.style.background = favMonogramColor(host);
    badge.textContent = letter;
    if (img.parentNode) img.parentNode.replaceChild(badge, img);
  };

  window.__ferrumFaviconCached = function (host, relPath) {
    if (!host || !relPath) return;
    if (!state.favicon_cache) state.favicon_cache = {};
    state.favicon_cache[host] = relPath;
    if (!isVhostUi) return;
    document.querySelectorAll('[data-fav-host]').forEach((el) => {
      if (el.dataset.favHost !== host) return;
      if (el.tagName === 'IMG') {
        const curSrc = el.getAttribute('src') || '';
        if (!curSrc.startsWith('favicons/') || !el.complete || el.naturalWidth === 0 || el.style.display === 'none') {
          el.style.display = '';
          el.dataset.favStage = '0';
          el.src = relPath;
        }
      } else if (el.classList.contains('fav-monogram')) {
        const img = document.createElement('img');
        img.src = relPath;
        img.draggable = false;
        img.referrerPolicy = 'no-referrer';
        img.dataset.favHost = host;
        img.dataset.favStage = '0';
        img.dataset.favLabel = el.dataset.favLabel || host[0].toUpperCase();
        img.dataset.favSize = el.dataset.favSize || '14';
        if (el.dataset.favStyle) {
          img.dataset.favStyle = el.dataset.favStyle;
          img.setAttribute('style', el.dataset.favStyle);
        }
        img.onerror = function () { window.__ferrumFavErr(this); };
        if (el.parentNode) el.parentNode.replaceChild(img, el);
      }
    });
  };

  function domainOf(rawUrl) {
    try { return new URL(rawUrl).hostname.replace(/^www\./, ''); }
    catch (_) { return rawUrl || ''; }
  }

  function formatTime(iso) {
    if (!iso) return '';
    try {
      return new Date(iso).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
    } catch (_) { return ''; }
  }

  function relativeTime(iso) {
    if (!iso) return '';
    try {
      const diffSec = Math.max(1, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
      if (diffSec < 60) return 'Il y a ' + diffSec + ' s';
      const min = Math.floor(diffSec / 60);
      if (min < 60) return 'Il y a ' + min + ' min';
      const hr = Math.floor(min / 60);
      if (hr < 24) return 'Il y a ' + hr + ' h';
      return 'Il y a ' + Math.floor(hr / 24) + ' j';
    } catch (_) { return ''; }
  }

  function formatBytes(bytes) {
    const n = Number(bytes || 0);
    if (n <= 0) return '0 B';
    if (n < 1024) return n + ' B';
    if (n < 1024 * 1024) return (n / 1024).toFixed(1) + ' KB';
    if (n < 1024 * 1024 * 1024) return (n / (1024 * 1024)).toFixed(1) + ' MB';
    return (n / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }

  function formatSpeed(bps) {
    const n = Number(bps || 0);
    if (n < 256) return '0.0 MB/s';
    if (n < 1024 * 1024) return (n / 1024).toFixed(1) + ' KB/s';
    return (n / (1024 * 1024)).toFixed(1) + ' MB/s';
  }

  function formatEta(received, total, bps) {
    if (!total || total <= received || !bps || bps < 256) return '';
    const sec = Math.max(1, Math.round((total - received) / bps));
    if (sec < 60) return '~' + sec + ' s restant';
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    if (m < 60) return `~${m} min ${s < 10 ? '0' : ''}${s} s restant`;
    return `~${Math.floor(m / 60)} h ${m % 60} min restant`;
  }

  function dlPercentFloat(d) {
    if (d.status === 'completed') return 100;
    if (d.total_bytes > 0) {
      return Math.min(99.9, Math.max(0, (d.bytes_received / d.total_bytes) * 100));
    }
    return -1; // indeterminate
  }

  function dlPercent(d) {
    const pf = dlPercentFloat(d);
    if (pf < 0) return -1;
    return d.status === 'completed' ? 100 : Math.min(99, Math.round(pf));
  }

  function dlPercentLabel(d) {
    const pf = dlPercentFloat(d);
    if (pf < 0) return '';
    if (d.status === 'completed') return '100%';
    return pf.toFixed(1) + '%';
  }

  function dlSizeLabel(d) {
    if (d.status === 'completed') {
      const sz = d.total_bytes || d.bytes_received;
      return sz > 0 ? formatBytes(sz) : 'Taille inconnue';
    }
    if (d.total_bytes > 0) {
      return `${formatBytes(d.bytes_received)} / ${formatBytes(d.total_bytes)}`;
    }
    if (d.bytes_received > 0) {
      return `${formatBytes(d.bytes_received)} / taille inconnue`;
    }
    return 'Connexion au serveur...';
  }

  function dlStatusMeta(d) {
    if (d.status === 'downloading') {
      const pctTxt = dlPercentLabel(d);
      const parts = [];
      if (pctTxt) parts.push(`${pctTxt} • ${dlSizeLabel(d)}`);
      else parts.push(dlSizeLabel(d));
      if (d.speed_bps >= 256) parts.push(formatSpeed(d.speed_bps));
      const eta = formatEta(d.bytes_received, d.total_bytes, d.speed_bps);
      if (eta) parts.push(eta);
      return parts.join(' • ');
    }
    if (d.status === 'paused') {
      const pctTxt = dlPercentLabel(d);
      return pctTxt
        ? `En pause (${pctTxt}) • ${dlSizeLabel(d)}`
        : `En pause • ${dlSizeLabel(d)}`;
    }
    if (d.status === 'completed') {
      const sz = d.total_bytes || d.bytes_received;
      return sz > 0 ? `Terminé • ${formatBytes(sz)}` : 'Terminé';
    }
    if (d.status === 'canceled') {
      return d.bytes_received > 0
        ? `Annulé (${formatBytes(d.bytes_received)} téléchargés)`
        : 'Annulé';
    }
    return d.total_bytes > 0
      ? `Interrompu • ${dlSizeLabel(d)}`
      : 'Échec du téléchargement';
  }

  function dlFileTypeStyle(filename) {
    const ext = ((filename || '').split('.').pop() || '').toLowerCase();
    if (['zip', 'rar', '7z', 'tar', 'gz', 'xz'].includes(ext))
      return { tag: ext.toUpperCase(), bg: 'rgba(245,158,11,0.16)', fg: '#f59e0b' };
    if (['exe', 'msi', 'bat', 'cmd', 'msix'].includes(ext))
      return { tag: ext.toUpperCase(), bg: 'rgba(66,133,244,0.18)', fg: '#60a5fa' };
    if (['png', 'jpg', 'jpeg', 'webp', 'gif', 'svg', 'ico'].includes(ext))
      return { tag: 'IMG', bg: 'rgba(16,185,129,0.16)', fg: '#34d399' };
    if (['mp4', 'mkv', 'webm', 'avi', 'mov'].includes(ext))
      return { tag: 'VID', bg: 'rgba(168,85,247,0.18)', fg: '#c084fc' };
    if (['mp3', 'wav', 'flac', 'ogg', 'm4a'].includes(ext))
      return { tag: 'AUD', bg: 'rgba(236,72,153,0.16)', fg: '#f472b6' };
    if (['pdf', 'doc', 'docx', 'txt', 'md', 'csv', 'xlsx'].includes(ext))
      return { tag: ext.slice(0, 3).toUpperCase(), bg: 'rgba(239,68,68,0.16)', fg: '#f87171' };
    return { tag: (ext && ext.length <= 4 ? ext.toUpperCase() : 'FIC'), bg: 'var(--accent-soft)', fg: 'var(--accent)' };
  }

  function updateDownloadButtonRing() {
    const btn = document.getElementById('btn-downloads');
    const ringSvg = document.getElementById('dl-ring-svg');
    const ringFill = document.getElementById('dl-ring-fill');
    const dlBadge = document.getElementById('dl-badge');
    if (!btn || !ringSvg || !ringFill || !dlBadge) return;

    const activeDls = state.downloads.filter(d => d.status === 'downloading');
    const pausedDls = state.downloads.filter(d => d.status === 'paused');
    const CIRC = 2 * Math.PI * 13.5; // ~84.82

    if (activeDls.length > 0) {
      btn.classList.remove('dl-ready-blink', 'dl-paused');
      btn.classList.add('dl-active');
      ringSvg.classList.remove('hidden');
      dlBadge.textContent = String(activeDls.length);
      dlBadge.classList.remove('hidden');

      let sumRec = 0, sumTot = 0;
      activeDls.forEach(d => {
        if (d.total_bytes > 0) { sumRec += d.bytes_received; sumTot += d.total_bytes; }
      });

      if (sumTot > 0) {
        const ratio = Math.min(0.99, Math.max(0.03, sumRec / sumTot));
        ringSvg.classList.remove('indeterminate');
        ringFill.style.strokeDashoffset = String((CIRC * (1 - ratio)).toFixed(2));
      } else {
        ringSvg.classList.add('indeterminate');
        ringFill.style.strokeDashoffset = String((CIRC * 0.68).toFixed(2));
      }
      const primary = activeDls[0];
      btn.title = `Téléchargement : ${primary.filename} (${dlStatusMeta(primary)})`;
    } else if (pausedDls.length > 0) {
      btn.classList.remove('dl-ready-blink', 'dl-active');
      btn.classList.add('dl-paused');
      ringSvg.classList.remove('hidden', 'indeterminate');
      let sumRec = 0, sumTot = 0;
      pausedDls.forEach(d => {
        if (d.total_bytes > 0) { sumRec += d.bytes_received; sumTot += d.total_bytes; }
      });
      const ratio = sumTot > 0 ? Math.min(0.99, Math.max(0.05, sumRec / sumTot)) : 0.35;
      ringFill.style.strokeDashoffset = String((CIRC * (1 - ratio)).toFixed(2));
      dlBadge.textContent = '⏸';
      dlBadge.classList.remove('hidden');
      btn.title = `${pausedDls.length} téléchargement(s) en pause — Cliquer pour reprendre`;
    } else if (dlReadyUnseen) {
      btn.classList.remove('dl-active', 'dl-paused');
      btn.classList.add('dl-ready-blink');
      ringSvg.classList.remove('hidden', 'indeterminate');
      ringFill.style.strokeDashoffset = '0';
      dlBadge.textContent = '✓';
      dlBadge.classList.remove('hidden');
      const latest = state.downloads.find(d => d.status === 'completed');
      btn.title = latest
        ? `Téléchargement prêt (100%) : ${latest.filename} — Cliquer pour ouvrir`
        : 'Téléchargement terminé (100%) — Cliquer pour ouvrir';
    } else {
      btn.classList.remove('dl-active', 'dl-ready-blink', 'dl-paused');
      ringSvg.classList.add('hidden');
      ringSvg.classList.remove('indeterminate');
      dlBadge.classList.add('hidden');
      btn.title = 'Téléchargements (Ctrl+J)';
    }
  }

  function activeTab() {
    return state.tabs.find(t => t.id === state.active_tab_id) || state.tabs[0] || null;
  }

  function isRealWebTab(tab) {
    return !!(tab && tab.url && !tab.url.startsWith('ferrum://'));
  }

  function showToast(msg) {
    const t = document.getElementById('toast');
    t.textContent = msg;
    t.classList.add('show');
    clearTimeout(t._timer);
    t._timer = setTimeout(() => t.classList.remove('show'), 2400);
  }

  function copyText(text, label = 'Copié dans le presse-papiers') {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(() => showToast(label)).catch(() => fallbackCopy(text, label));
    } else {
      fallbackCopy(text, label);
    }
  }
  function fallbackCopy(text, label) {
    const ta = document.createElement('textarea');
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    document.execCommand('copy');
    ta.remove();
    showToast(label);
  }

  // =========================================================================
  // PIXEL-PERFECT LAYOUT SYNC WITH RUST
  // =========================================================================
  function measureAndSyncExtPopup(openExtId = null) {
    requestAnimationFrame(() => {
      const slot = document.getElementById('ext-popup-slot');
      if (!slot) return;
      const r = slot.getBoundingClientRect();
      if (r.width < 120 || r.height < 100) return;
      const bounds = {
        x: Math.round(r.left),
        y: Math.round(r.top),
        w: Math.round(r.width),
        h: Math.round(r.height)
      };
      if (openExtId) {
        ipc('open_extension_popup_panel', { id: openExtId, ...bounds });
      } else if (activeSidePanel === 'ext_card' && activeExtCardId) {
        ipc('popup_bounds_update', bounds);
      }
    });
  }

  function syncLayout(force = false) {
    requestAnimationFrame(() => {
      const header = document.getElementById('chrome-header');
      const top = state.is_fullscreen ? 0 : Math.ceil(header.getBoundingClientRect().height);
      const side = activeSidePanel ? 356 : 0;
      if (force || top !== lastLayoutSent.top || side !== lastLayoutSent.side) {
        lastLayoutSent = { top, side };
        ipc('layout_update', { top_offset: top, side_width: side });
      }
      if (activeSidePanel === 'ext_card' && activeExtCardId) {
        measureAndSyncExtPopup(null);
      }
    });
  }
  let resizeRafId = 0;
  let resizeBmTimer = 0;
  window.addEventListener('resize', () => {
    if (resizeRafId) return;
    resizeRafId = requestAnimationFrame(() => {
      resizeRafId = 0;
      renderTabs();
      syncLayout(false);
      clearTimeout(resizeBmTimer);
      resizeBmTimer = setTimeout(() => renderBookmarksBar(true), 45);
    });
  });

  // =========================================================================
  // RENDER TABS — Chrome-exact adaptive compression, Ferrum swirl logo & 60 FPS keyed DOM diffing!
  // =========================================================================
  const FERRUM_LOGO_SRC = (() => {
    const img = document.getElementById('ferrum-brand-logo');
    return img ? img.getAttribute('src') || '' : '';
  })();

  function internalIcon(url) {
    const route = (url || '').split('?')[0];
    if (route === 'ferrum://newtab') {
      return FERRUM_LOGO_SRC
        ? `<img class="ferrum-tab-logo" width="16" height="16" src="${esc(FERRUM_LOGO_SRC)}" alt="Ferrum" draggable="false" />`
        : ic('bolt', 'ic ic-sm');
    }
    if (route === 'ferrum://welcome') {
      return FERRUM_LOGO_SRC
        ? `<img class="ferrum-tab-logo" width="16" height="16" src="${esc(FERRUM_LOGO_SRC)}" alt="Ferrum" draggable="false" />`
        : ic('bolt', 'ic ic-sm');
    }
    if (route === 'ferrum://passwords') return ic('key', 'ic ic-sm');
    if (route === 'ferrum://extensions') return ic('puzzle', 'ic ic-sm');
    if (route === 'ferrum://settings') return ic('settings', 'ic ic-sm');
    if (route === 'ferrum://history') return ic('history', 'ic ic-sm');
    if (route === 'ferrum://bookmarks') return ic('star', 'ic ic-sm');
    if (route === 'ferrum://downloads') return ic('download', 'ic ic-sm');
    return ic('info', 'ic ic-sm');
  }

  function computeTabIconSpec(tab) {
    if (tab.is_loading) return { key: 'loading', html: '<div class="tab-spinner"></div>' };
    if (tab.is_incognito) return { key: 'incog', html: `<div class="tab-favicon">${ic('incognito', 'ic ic-sm')}</div>` };
    if (tab.url.startsWith('ferrum://')) {
      const route = tab.url.split('?')[0];
      return { key: 'int:' + route, html: `<div class="tab-favicon">${internalIcon(tab.url)}</div>` };
    }
    const favImg = faviconImgHtml(tab.url, tab.title, 16);
    if (favImg) {
      return { key: 'fav:' + faviconHostOf(tab.url), html: `<div class="tab-favicon">${favImg}</div>` };
    }
    return { key: 'globe', html: `<div class="tab-favicon">${ic('globe', 'ic ic-sm')}</div>` };
  }

  const tabDomMap = new Map();

  function createTabElement(tab) {
    const el = document.createElement('div');
    el.className = 'tab tab-entering';
    el.dataset.tabId = String(tab.id);
    el.innerHTML = `<span class="tab-icon-slot"></span><span class="tab-title"></span><span class="tab-sleep-dot" style="display:none;" title="En veille (RAM économisée)">${ic('moon', 'ic ic-sm')}</span><button class="tab-close" title="Fermer l'onglet">${ic('close', 'ic ic-sm')}</button>`;

    el.addEventListener('mousedown', (e) => {
      if (e.button !== 0 || e.target.closest('.tab-close')) return;
      const tid = Number(el.dataset.tabId);
      dragTabState = {
        tabId: tid,
        el,
        startX: e.clientX,
        startY: e.clientY,
        detaching: false,
        reordered: false,
        moved: false
      };
    });

    el.addEventListener('click', (e) => {
      if (window.__ferrumJustDraggedTab) {
        window.__ferrumJustDraggedTab = false;
        return;
      }
      const tid = Number(el.dataset.tabId);
      if (e.target.closest('.tab-close')) {
        e.stopPropagation();
        hideTabContextBar();
        ipc('close_tab', { id: tid });
      } else {
        hideTabContextBar();
        ipc('switch_tab', { id: tid });
      }
    });

    el.addEventListener('auxclick', (e) => {
      if (e.button === 1) {
        e.preventDefault();
        ipc('close_tab', { id: Number(el.dataset.tabId) });
      }
    });

    el.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      openTabContextBar(Number(el.dataset.tabId));
    });

    return el;
  }

  function renderTabs() {
    if (dragTabState && dragTabState.moved) return;
    const container = document.getElementById('tabs-container');
    if (!container) return;

    // Compute exact Chrome-style adaptive width across all unpinned tabs!
    const strip = document.getElementById('tab-strip');
    const stripW = (strip && strip.clientWidth) || window.innerWidth || 1280;
    const pinnedCount = state.tabs.reduce((n, t) => n + (t.is_pinned ? 1 : 0), 0);
    const unpinnedCount = Math.max(1, state.tabs.length - pinnedCount);
    // Reserve space for tab-search (32) + brand logo (34) + '+' button (34) + drag-spacer (28) + window controls (138) + padding (20)
    const availW = Math.max(180, stripW - 286 - pinnedCount * 40);
    const targetW = Math.max(32, Math.min(240, Math.floor(availW / unpinnedCount)));
    const densityClass = targetW < 68 ? ' tab-compact' : (targetW < 110 ? ' tab-medium' : '');

    const aliveIds = new Set();
    const newlyAdded = [];

    state.tabs.forEach((tab, idx) => {
      aliveIds.add(tab.id);
      let el = tabDomMap.get(tab.id);
      const isNew = !el;
      if (!el) {
        el = createTabElement(tab);
        tabDomMap.set(tab.id, el);
        newlyAdded.push(el);
      }

      const nextClass = 'tab'
        + (isNew ? ' tab-entering' : '')
        + (tab.id === state.active_tab_id ? ' active' : '')
        + (tab.is_pinned ? ' pinned' : densityClass)
        + (tab.is_incognito ? ' incognito' : '')
        + (tab.is_sleeping ? ' sleeping' : '');
      if (el.className !== nextClass) el.className = nextClass;

      const desiredW = tab.is_pinned ? '40px' : (targetW + 'px');
      if (el.style.width !== desiredW) el.style.width = desiredW;

      const nextTitleAttr = (tab.title || 'Nouvel onglet')
        + (tab.is_sleeping ? ' (En veille — RAM économisée)' : '')
        + '\nGlisser vers le bas pour détacher • Clic droit pour options';
      if (el.title !== nextTitleAttr) el.title = nextTitleAttr;

      const iconSpec = computeTabIconSpec(tab);
      if (el.dataset.iconKey !== iconSpec.key) {
        el.dataset.iconKey = iconSpec.key;
        const slot = el.querySelector('.tab-icon-slot');
        if (slot) slot.innerHTML = iconSpec.html;
      }

      const titleEl = el.querySelector('.tab-title');
      const displayTitle = tab.title || 'Nouvel onglet';
      if (titleEl && titleEl.textContent !== displayTitle) {
        titleEl.textContent = displayTitle;
      }

      const sleepEl = el.querySelector('.tab-sleep-dot');
      if (sleepEl) {
        const wantDisp = tab.is_sleeping ? '' : 'none';
        if (sleepEl.style.display !== wantDisp) sleepEl.style.display = wantDisp;
      }

      // Maintain exact order without tearing down existing nodes!
      const currentAtIdx = container.children[idx];
      if (currentAtIdx !== el) {
        container.insertBefore(el, currentAtIdx || null);
      }
    });

    // Remove closed tab nodes cleanly so remaining tabs smoothly expand wider!
    for (const [tid, el] of tabDomMap.entries()) {
      if (!aliveIds.has(tid)) {
        el.remove();
        tabDomMap.delete(tid);
      }
    }

    // Trigger smooth entry width slide for newly opened tabs
    if (newlyAdded.length) {
      requestAnimationFrame(() => {
        newlyAdded.forEach(el => el.classList.remove('tab-entering'));
      });
    }
  }

  function clearFolderBmDragVisuals() {
    const ghost = document.getElementById('bm-drag-ghost');
    const ind = document.getElementById('bm-drop-indicator');
    const bmBar = document.getElementById('bookmarks-bar');
    if (ghost) ghost.classList.add('hidden');
    if (ind) ind.classList.add('hidden');
    if (bmBar) bmBar.classList.remove('bm-drop-active');
    document.querySelectorAll('.bm-folder-row.drop-before, .bm-folder-row.drop-after, .bm-folder-row.bm-drag-source').forEach(el => {
      el.classList.remove('drop-before', 'drop-after', 'bm-drag-source');
    });
    document.querySelectorAll('.bm-folder-btn.drop-target').forEach(el => el.classList.remove('drop-target'));
  }

  function handleFolderBmPointerMove(e) {
    if (!dragFolderBmState) return;
    const st = dragFolderBmState;
    const dist = Math.hypot(e.clientX - st.startX, e.clientY - st.startY);
    if (!st.moved && dist > 5) {
      st.moved = true;
      if (st.pointerId != null) {
        try { document.documentElement.setPointerCapture(st.pointerId); } catch (_) {}
      }
      if (st.rowEl) st.rowEl.classList.add('bm-drag-source');
      const ghost = document.getElementById('bm-drag-ghost');
      if (ghost) {
        const favImg = faviconImgHtml(st.url, st.title, 14);
        ghost.innerHTML = `${favImg || ic('star', 'ic ic-sm')}<span>${esc(st.title)}</span>`;
        ghost.classList.remove('hidden');
      }
    }
    if (st.moved) {
      const ghost = document.getElementById('bm-drag-ghost');
      if (ghost) {
        ghost.style.transform = `translate3d(${Math.round(e.clientX + 12)}px, ${Math.round(e.clientY - 14)}px, 0)`;
      }
      const bmBar = document.getElementById('bookmarks-bar');
      const ind = document.getElementById('bm-drop-indicator');
      const barRect = bmBar && !bmBar.classList.contains('hidden') ? bmBar.getBoundingClientRect() : null;
      const overBar = barRect && e.clientY >= barRect.top - 18 && e.clientY <= barRect.bottom + 18 && e.clientX >= barRect.left && e.clientX <= barRect.right;

      document.querySelectorAll('.bm-folder-row.drop-before, .bm-folder-row.drop-after').forEach(el => {
        el.classList.remove('drop-before', 'drop-after');
      });

      if (overBar) {
        bmBar.classList.add('bm-drop-active');
        const visibleBtns = Array.from(bmBar.querySelectorAll('.bm-draggable'));
        let idx = visibleBtns.length;
        let indX = barRect.left + 10;
        if (visibleBtns.length > 0) {
          indX = visibleBtns[visibleBtns.length - 1].getBoundingClientRect().right + 2;
          for (let i = 0; i < visibleBtns.length; i++) {
            const r = visibleBtns[i].getBoundingClientRect();
            const mid = r.left + r.width / 2;
            if (e.clientX < mid) {
              idx = i;
              indX = r.left - 2;
              break;
            }
          }
        }
        st.targetBarIndex = idx;
        st.targetFolderId = null;
        if (ind) {
          ind.style.left = `${Math.round(indX)}px`;
          ind.style.top = `${Math.round(barRect.top + 3)}px`;
          ind.style.height = `${Math.max(18, Math.round(barRect.height - 6))}px`;
          ind.classList.remove('hidden');
        }
      } else {
        if (bmBar) bmBar.classList.remove('bm-drop-active');
        if (ind) ind.classList.add('hidden');
        st.targetBarIndex = -1;
        st.targetFolderId = null;
        const spContent = document.getElementById('side-panel-content');
        const spRect = spContent ? spContent.getBoundingClientRect() : null;
        if (spRect && e.clientX >= spRect.left && e.clientX <= spRect.right && e.clientY >= spRect.top && e.clientY <= spRect.bottom) {
          const rows = Array.from(spContent.querySelectorAll('.bm-folder-row'));
          for (const r of rows) {
            if (r.dataset.bmId === st.bmId) continue;
            const rr = r.getBoundingClientRect();
            if (e.clientY >= rr.top - 4 && e.clientY <= rr.bottom + 4) {
              const after = e.clientY > (rr.top + rr.height / 2);
              r.classList.add(after ? 'drop-after' : 'drop-before');
              st.targetFolderId = r.dataset.bmId;
              st.targetFolderAfter = after;
              break;
            }
          }
        }
      }
    }
  }

  function finishFolderBmPointerDrag(cancel) {
    if (!dragFolderBmState) return;
    const st = dragFolderBmState;
    dragFolderBmState = null;
    if (st.pointerId != null) {
      try { document.documentElement.releasePointerCapture(st.pointerId); } catch (_) {}
    }
    clearFolderBmDragVisuals();
    if (!cancel && st.moved) {
      window.__ferrumJustDraggedBm = true;
      setTimeout(() => { window.__ferrumJustDraggedBm = false; }, 160);
      const bmBar = document.getElementById('bookmarks-bar');
      if (st.targetBarIndex >= 0 && bmBar) {
        const visibleIds = Array.from(bmBar.querySelectorAll('.bm-draggable'))
          .map(c => c.dataset.bmId)
          .filter(id => id && id !== st.bmId);
        const idx = Math.max(0, Math.min(st.targetBarIndex, visibleIds.length));
        visibleIds.splice(idx, 0, st.bmId);
        const restIds = state.bookmarks
          .map(b => b.id)
          .filter(id => id !== st.bmId && !visibleIds.includes(id));
        ipc('apply_bookmark_order', { ids: visibleIds.concat(restIds), ensure_on_bar_id: st.bmId });
      } else if (st.targetFolderId) {
        const ids = state.bookmarks.map(b => b.id).filter(id => id !== st.bmId);
        const targetIdx = ids.indexOf(st.targetFolderId);
        if (targetIdx >= 0) {
          ids.splice(st.targetFolderAfter ? targetIdx + 1 : targetIdx, 0, st.bmId);
          ipc('apply_bookmark_order', { ids });
        }
      }
    }
  }

  window.addEventListener('pointermove', handleFolderBmPointerMove);
  window.addEventListener('pointerup', () => finishFolderBmPointerDrag(false));
  window.addEventListener('pointercancel', () => finishFolderBmPointerDrag(true));

  window.addEventListener('mousemove', (e) => {
    if (dragFolderBmState) return;
    if (dragBmState) {
      const dx = e.clientX - dragBmState.startX;
      const dy = e.clientY - (dragBmState.startY || e.clientY);
      if (!dragBmState.moved && (Math.abs(dx) > 4 || Math.abs(dy) > 6)) {
        dragBmState.moved = true;
        dragBmState.el.classList.add('dragging');
      }
      if (dragBmState.moved) {
        dragBmState.el.style.transform = `translate(${dx}px, ${dy > 16 ? Math.min(dy, 40) : 0}px)`;
        const bmBar = document.getElementById('bookmarks-bar');
        const folderBtn = bmBar ? bmBar.querySelector('.bm-folder-btn') : null;
        const sidePanelEl = document.getElementById('side-panel');
        let overFolder = false;
        if (folderBtn) {
          const fr = folderBtn.getBoundingClientRect();
          if (e.clientX >= fr.left - 6 && e.clientX <= fr.right + 6 && e.clientY >= fr.top - 8 && e.clientY <= fr.bottom + 14) {
            overFolder = true;
          }
        }
        if (!overFolder && activeSidePanel === 'bm_overflow' && sidePanelEl && !sidePanelEl.classList.contains('hidden')) {
          const sr = sidePanelEl.getBoundingClientRect();
          if (e.clientX >= sr.left && e.clientX <= sr.right && e.clientY >= sr.top && e.clientY <= sr.bottom) {
            overFolder = true;
          }
        }
        dragBmState.dropIntoFolder = overFolder;
        if (folderBtn) folderBtn.classList.toggle('drop-target', overFolder);
        if (overFolder) return;

        const dragRect = dragBmState.el.getBoundingClientRect();
        const dragCenter = dragRect.left + dragRect.width / 2;
        const siblings = Array.from(bmBar.querySelectorAll('.bm-draggable')).filter(c => c !== dragBmState.el);

        for (const sib of siblings) {
          const r = sib.getBoundingClientRect();
          const mid = r.left + r.width / 2;
          const isBefore = !!(dragBmState.el.compareDocumentPosition(sib) & Node.DOCUMENT_POSITION_PRECEDING);
          const isAfter = !!(dragBmState.el.compareDocumentPosition(sib) & Node.DOCUMENT_POSITION_FOLLOWING);

          if ((isBefore && dragCenter < mid) || (isAfter && dragCenter > mid)) {
            const items = Array.from(bmBar.querySelectorAll('.bm-draggable'));
            const oldLefts = new Map();
            items.forEach(ch => oldLefts.set(ch, ch.getBoundingClientRect().left));
            const oldSlotLeft = dragBmState.el.offsetLeft;

            if (isBefore) bmBar.insertBefore(dragBmState.el, sib);
            else bmBar.insertBefore(dragBmState.el, sib.nextSibling);

            const slotShift = dragBmState.el.offsetLeft - oldSlotLeft;
            dragBmState.startX += slotShift;
            dragBmState.el.style.transform = `translateX(${e.clientX - dragBmState.startX}px)`;

            items.forEach(ch => {
              if (ch === dragBmState.el) return;
              const oldL = oldLefts.get(ch);
              const newL = ch.getBoundingClientRect().left;
              const delta = oldL - newL;
              if (Math.abs(delta) > 0.5) {
                ch.style.transition = 'none';
                ch.style.transform = `translateX(${delta}px)`;
                void ch.offsetWidth;
                ch.style.transition = 'transform 170ms cubic-bezier(0.2, 0, 0, 1)';
                ch.style.transform = 'translateX(0)';
                ch.addEventListener('transitionend', () => {
                  ch.style.transition = '';
                  ch.style.transform = '';
                }, { once: true });
              }
            });

            dragBmState.reordered = true;
            break;
          }
        }
      }
      return;
    }
    if (!dragTabState) return;
    const dx = e.clientX - dragTabState.startX;
    const dy = e.clientY - dragTabState.startY;
    if (dragTabState.nativeDrag) return;
    if (Math.abs(dx) > 4 || Math.abs(dy) > 4) {
      dragTabState.moved = true;
      dragTabState.el.classList.add('dragging');
    }

    // Native cross-window drag (120 Hz Win32):
    // - Single-tab window: dragging the tab moves the window smoothly & magnetically snaps back into another Ferrum window!
    // - Multi-tab window: pulling the tab clearly out of the tab strip detaches OR merges directly into another Ferrum window!
    const singleTabWindow = state.tabs.length <= 1;
    const shouldHandOffNative = singleTabWindow
      ? Math.hypot(dx, dy) > 8
      : (dy > 42 || dy < -26);
    if (shouldHandOffNative) {
      dragTabState.nativeDrag = true;
      dragTabState.detaching = true;
      window.__ferrumJustDraggedTab = true;
      if (!singleTabWindow && dragTabState.el) {
        // Chrome-exact tear-out: smoothly collapse the torn-out tab in the strip while the 240 Hz floating card glides under cursor!
        dragTabState.el.classList.remove('dragging');
        dragTabState.el.style.transform = '';
        dragTabState.el.classList.add('tab-torn-out');
      }
      ipc('start_tab_window_drag', { id: dragTabState.tabId });
      return;
    }

    const hint = document.getElementById('detach-hint');
    dragTabState.detaching = false;
    if (hint) hint.classList.add('hidden');
    if (dragTabState.moved) {
        // Silky Chrome-style live pointer follow + FLIP neighbor sliding animation!
        dragTabState.el.style.transform = `translateX(${dx}px)`;

        const container = document.getElementById('tabs-container');
        const dragRect = dragTabState.el.getBoundingClientRect();
        const dragCenter = dragRect.left + dragRect.width / 2;
        const siblings = Array.from(container.children).filter(c => c !== dragTabState.el);

        for (const sib of siblings) {
          const r = sib.getBoundingClientRect();
          const mid = r.left + r.width / 2;
          const isBefore = !!(dragTabState.el.compareDocumentPosition(sib) & Node.DOCUMENT_POSITION_PRECEDING);
          const isAfter = !!(dragTabState.el.compareDocumentPosition(sib) & Node.DOCUMENT_POSITION_FOLLOWING);

          if ((isBefore && dragCenter < mid) || (isAfter && dragCenter > mid)) {
            // FLIP Step 1: record First positions of all tabs
            const oldLefts = new Map();
            Array.from(container.children).forEach(ch => oldLefts.set(ch, ch.getBoundingClientRect().left));
            const oldDragSlotLeft = dragTabState.el.offsetLeft;

            // FLIP Step 2: swap DOM position
            if (isBefore) container.insertBefore(dragTabState.el, sib);
            else container.insertBefore(dragTabState.el, sib.nextSibling);

            // Keep dragged tab glued smoothly under mouse pointer with zero jump!
            const slotShift = dragTabState.el.offsetLeft - oldDragSlotLeft;
            dragTabState.startX += slotShift;
            const newDx = e.clientX - dragTabState.startX;
            dragTabState.el.style.transform = `translateX(${newDx}px)`;

            // FLIP Step 3 & 4: animate every shifted sibling smoothly!
            Array.from(container.children).forEach(ch => {
              if (ch === dragTabState.el) return;
              const oldL = oldLefts.get(ch);
              const newL = ch.getBoundingClientRect().left;
              const delta = oldL - newL;
              if (Math.abs(delta) > 0.5) {
                ch.style.transition = 'none';
                ch.style.transform = `translateX(${delta}px)`;
                void ch.offsetWidth; // force reflow
                ch.style.transition = 'transform 180ms cubic-bezier(0.2, 0, 0, 1)';
                ch.style.transform = 'translateX(0)';
                ch.addEventListener('transitionend', () => {
                  ch.style.transition = '';
                  ch.style.transform = '';
                }, { once: true });
              }
            });

            dragTabState.reordered = true;
            break;
          }
        }
      }
  });

  window.addEventListener('mouseup', (e) => {
    if (dragFolderBmState) {
      finishFolderBmPointerDrag(false);
      return;
    }
    if (dragBmState) {
      const st = dragBmState;
      dragBmState = null;
      document.querySelectorAll('.bm-folder-btn.drop-target').forEach(el => el.classList.remove('drop-target'));
      if (st.moved) {
        window.__ferrumJustDraggedBm = true;
        setTimeout(() => { window.__ferrumJustDraggedBm = false; }, 150);
        st.el.classList.remove('dragging');

        const bmBar = document.getElementById('bookmarks-bar');
        if (st.dropIntoFolder) {
          st.el.style.transform = '';
          const visibleIds = Array.from(bmBar.querySelectorAll('.bm-draggable'))
            .map(c => c.dataset.bmId)
            .filter(id => id && id !== st.bmId);
          const overflowIds = overflowBookmarks.map(b => b.id).filter(id => id !== st.bmId);
          const restIds = state.bookmarks
            .map(b => b.id)
            .filter(id => id !== st.bmId && !visibleIds.includes(id) && !overflowIds.includes(id));
          ipc('apply_bookmark_order', { ids: visibleIds.concat([st.bmId], overflowIds, restIds) });
          return;
        }

        st.el.classList.add('settling');
        requestAnimationFrame(() => { st.el.style.transform = 'translateX(0)'; });

        const visibleIds = Array.from(bmBar.querySelectorAll('.bm-draggable'))
          .map(c => c.dataset.bmId)
          .filter(Boolean);
        const overflowIds = overflowBookmarks.map(b => b.id);
        const ids = visibleIds.concat(overflowIds);

        setTimeout(() => {
          st.el.classList.remove('settling');
          st.el.style.transform = '';
          if (st.reordered && ids.length > 0) {
            ipc('apply_bookmark_order', { ids });
          }
        }, 155);
      } else {
        st.el.classList.remove('dragging');
        st.el.style.transform = '';
      }
      return;
    }
    if (!dragTabState) return;
    if (dragTabState.nativeDrag) return;
    const st = dragTabState;
    dragTabState = null;
    document.getElementById('detach-hint').classList.add('hidden');

    if (st.detaching) {
      st.el.classList.remove('dragging');
      st.el.style.transform = '';
      window.__ferrumJustDraggedTab = true;
      setTimeout(() => { window.__ferrumJustDraggedTab = false; }, 120);
      ipc('detach_tab', { id: st.tabId, screen_x: e.screenX, screen_y: e.screenY });
      return;
    }

    if (st.moved) {
      window.__ferrumJustDraggedTab = true;
      setTimeout(() => { window.__ferrumJustDraggedTab = false; }, 140);
      // Smoothly glide dragged tab into its resting slot
      st.el.classList.remove('dragging');
      st.el.classList.add('settling');
      requestAnimationFrame(() => { st.el.style.transform = 'translateX(0)'; });

      const container = document.getElementById('tabs-container');
      const ids = Array.from(container.children).map(c => Number(c.dataset.tabId)).filter(Boolean);

      setTimeout(() => {
        st.el.classList.remove('settling');
        st.el.style.transform = '';
        if (st.reordered && ids.length === state.tabs.length) {
          ipc('apply_tab_order', { ids });
        }
      }, 155);
    } else {
      st.el.classList.remove('dragging');
      st.el.style.transform = '';
    }
  });

  // Safety cleanup if window loses focus mid-drag so a tab or bookmark never stays stuck
  window.addEventListener('blur', () => {
    if (dragFolderBmState) {
      finishFolderBmPointerDrag(true);
    }
    if (dragBmState) {
      dragBmState.el.classList.remove('dragging', 'settling');
      dragBmState.el.style.transform = '';
      dragBmState = null;
      document.querySelectorAll('.bm-folder-btn.drop-target').forEach(el => el.classList.remove('drop-target'));
      renderBookmarksBar();
    }
    if (dragTabState) {
      dragTabState.el.classList.remove('dragging', 'settling');
      dragTabState.el.style.transform = '';
      dragTabState = null;
      document.getElementById('detach-hint').classList.add('hidden');
      renderTabs();
    }
  });

  // Tab Right-Click Quick Action Bar
  function openTabContextBar(tabId) {
    const tab = state.tabs.find(t => t.id === tabId);
    if (!tab) return;
    contextTabId = tabId;
    const bar = document.getElementById('tab-context-bar');
    bar.classList.remove('hidden');
    bar.innerHTML = `
      <span style="font-size:12px;color:var(--text-secondary);max-width:180px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-right:4px;">
        <strong>${esc(tab.title)}</strong>
      </span>
      <button class="btn btn-primary btn-sm" id="tc-detach">${ic('detach', 'ic ic-sm')} Détacher (nouvelle fenêtre)</button>
      <button class="btn btn-sm" id="tc-pin">${ic('pin', 'ic ic-sm')} ${tab.is_pinned ? 'Désépingler' : 'Épingler'}</button>
      <button class="btn btn-sm" id="tc-dup">${ic('copy', 'ic ic-sm')} Dupliquer</button>
      ${tab.id !== state.active_tab_id && isRealWebTab(tab) ? `<button class="btn btn-sm" id="tc-sleep">${ic('moon', 'ic ic-sm')} Mettre en veille</button>` : ''}
      <button class="btn btn-sm" id="tc-others">Fermer les autres</button>
      <button class="btn btn-danger btn-sm" id="tc-close">${ic('close', 'ic ic-sm')} Fermer</button>
      <button class="icon-btn" id="tc-dismiss" style="margin-left:auto;width:26px;height:26px;">${ic('close', 'ic ic-sm')}</button>
    `;
    bar.querySelector('#tc-detach').onclick = () => { hideTabContextBar(); ipc('detach_tab', { id: tabId }); };
    bar.querySelector('#tc-pin').onclick = () => { hideTabContextBar(); ipc('pin_tab', { id: tabId }); };
    bar.querySelector('#tc-dup').onclick = () => { hideTabContextBar(); ipc('duplicate_tab', { id: tabId }); };
    const sl = bar.querySelector('#tc-sleep');
    if (sl) sl.onclick = () => { hideTabContextBar(); ipc('hibernate_tab', { id: tabId }); };
    bar.querySelector('#tc-others').onclick = () => { hideTabContextBar(); ipc('close_other_tabs', { id: tabId }); };
    bar.querySelector('#tc-close').onclick = () => { hideTabContextBar(); ipc('close_tab', { id: tabId }); };
    bar.querySelector('#tc-dismiss').onclick = () => hideTabContextBar();
    syncLayout(true);
  }

  function hideTabContextBar() {
    if (contextTabId === null) return;
    contextTabId = null;
    document.getElementById('tab-context-bar').classList.add('hidden');
    syncLayout(true);
  }

  function openExtensionTopBar(ext) {
    contextTabId = -3;
    const bar = document.getElementById('tab-context-bar');
    bar.classList.remove('hidden');
    const iconHtml = ext.icon_data_url
      ? `<img src="${esc(ext.icon_data_url)}" style="width:18px;height:18px;border-radius:4px;" />`
      : ic(ext.icon || 'puzzle', 'ic ic-sm');
    bar.innerHTML = `
      <span style="display:inline-flex;align-items:center;gap:7px;font-size:12.5px;margin-right:6px;">
        ${iconHtml}
        <strong>${esc(ext.name)}</strong>
        <span class="pill-tag pill-green">Activée</span>
      </span>
      <button class="btn btn-danger btn-sm" id="exb-disable">Désactiver</button>
      ${ext.popup_path ? `<button class="btn btn-primary btn-sm" id="exb-popup">${ic('detach', 'ic ic-sm')} Ouvrir l'interface</button>` : ''}
      <button class="btn btn-sm" id="exb-manage">${ic('settings', 'ic ic-sm')} Gérer</button>
      ${!ext.builtin ? `<button class="btn btn-sm" id="exb-rm">${ic('trash', 'ic ic-sm')} Supprimer</button>` : ''}
      <button class="icon-btn" id="exb-close" style="margin-left:auto;width:26px;height:26px;">${ic('close', 'ic ic-sm')}</button>
    `;
    bar.querySelector('#exb-disable').onclick = () => { hideTabContextBar(); ipc('toggle_extension', { id: ext.id }); };
    const pop = bar.querySelector('#exb-popup');
    if (pop) pop.onclick = () => { hideTabContextBar(); ipc('open_extension_popup', { id: ext.id }); };
    bar.querySelector('#exb-manage').onclick = () => { hideTabContextBar(); ipc('new_tab', { url: 'ferrum://extensions' }); };
    const rm = bar.querySelector('#exb-rm');
    if (rm) rm.onclick = () => { hideTabContextBar(); ipc('remove_extension', { id: ext.id }); };
    bar.querySelector('#exb-close').onclick = () => hideTabContextBar();
    syncLayout(true);
  }

  let cwsDismissedUrl = '';
  function updateChromeWebStoreBanner(tab) {
    const banner = document.getElementById('cws-banner');
    const url = (tab && tab.url) || '';
    const isCwsDetail = /(chromewebstore\.google\.com\/detail\/|chrome\.google\.com\/webstore\/detail\/)/i.test(url)
      && /[a-p]{32}/.test(url);
    if (isCwsDetail && url !== cwsDismissedUrl) {
      banner.classList.remove('hidden');
      document.getElementById('cws-install-btn').onclick = () => {
        cwsDismissedUrl = url;
        banner.classList.add('hidden');
        syncLayout(true);
        ipc('download_chrome_extension', { url });
      };
      document.getElementById('cws-dismiss-btn').onclick = () => {
        cwsDismissedUrl = url;
        banner.classList.add('hidden');
        syncLayout(true);
      };
    } else {
      banner.classList.add('hidden');
    }
  }

  function openBookmarkContextBar(bm) {
    contextTabId = -1;
    const bar = document.getElementById('tab-context-bar');
    bar.classList.remove('hidden');
    bar.innerHTML = `
      <span style="font-size:12px;color:var(--text-secondary);max-width:190px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-right:4px;">
        Favori : <strong>${esc(bm.title)}</strong>
      </span>
      <button class="btn btn-primary btn-sm" id="bc-edit">${ic('edit', 'ic ic-sm')} Renommer / Modifier</button>
      <button class="btn btn-sm" id="bc-newtab">${ic('newTab', 'ic ic-sm')} Nouvel onglet</button>
      <button class="btn btn-sm" id="bc-copy">${ic('copy', 'ic ic-sm')} Copier le lien</button>
      <button class="btn btn-danger btn-sm" id="bc-del">${ic('trash', 'ic ic-sm')} Supprimer</button>
      <button class="icon-btn" id="bc-dismiss" style="margin-left:auto;width:26px;height:26px;">${ic('close', 'ic ic-sm')}</button>
    `;
    bar.querySelector('#bc-edit').onclick = () => { hideTabContextBar(); openBookmarkModal(bm); };
    bar.querySelector('#bc-newtab').onclick = () => { hideTabContextBar(); ipc('new_tab', { url: bm.url }); };
    bar.querySelector('#bc-copy').onclick = () => { hideTabContextBar(); copyText(bm.url, 'Lien du favori copié'); };
    bar.querySelector('#bc-del').onclick = () => { hideTabContextBar(); ipc('delete_bookmark', { id: bm.id }); };
    bar.querySelector('#bc-dismiss').onclick = () => hideTabContextBar();
    syncLayout(true);
  }

  // =========================================================================
  // RENDER TOOLBAR & BOOKMARKS BAR
  // =========================================================================
  let lastExtBarSig = '';
  let lastProfileSig = '';
  let lastBookmarksSig = '';
  function renderTheme() {
    const tab = activeTab();
    const isIncog = !!(tab && tab.is_incognito);
    document.body.className = isIncog
      ? 'theme-midnight incognito-window'
      : ('theme-' + (state.config.theme || 'dark'));
    document.getElementById('chrome-header').classList.toggle('fullscreen-hidden', !!state.is_fullscreen);
  }

  function updateProgressMetrics(u) {
    const rec = Number((u && u.bytes_downloaded) || 0);
    const tot = Number((u && u.total_bytes) || (u && u.available && u.available.asset_size) || 0);
    const spd = Number((u && u.speed_bps) || 0);
    const pct = tot > 0 ? Math.min(99.9, Math.max(0, (rec / tot) * 100)) : 0;
    return { rec, tot, spd, pct };
  }

  function openUpdateModal() {
    const u = state.update || {};
    const info = u.available;
    if (!info) {
      ipc('check_updates');
      return;
    }
    const { rec, tot, spd, pct } = updateProgressMetrics(u);
    const isDl = u.status === 'downloading';
    const isInst = u.status === 'installing';
    const notesHtml = info.notes
      ? esc(info.notes).replace(/\r?\n/g, '<br>')
      : 'Améliorations de performance, correctifs de sécurité et nouvelles fonctionnalités Ferrum.';
    showModal(`
      <h3 style="display:flex;align-items:center;gap:9px;">
        <span style="width:30px;height:30px;border-radius:50%;background:rgba(16,185,129,0.16);color:#10b981;display:inline-flex;align-items:center;justify-content:center;">${ic('download', 'ic ic-sm')}</span>
        Mise à jour Ferrum v${esc(info.version)}
      </h3>
      <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;margin:6px 0 12px;font-size:12px;color:var(--text-secondary);">
        <span class="pill-tag">Actuelle : v${esc(u.current_version || '2.1.0')}</span>
        <span>→</span>
        <span class="pill-tag pill-green">Nouvelle : v${esc(info.version)}</span>
        ${info.asset_size > 0 ? `<span class="pill-tag">${esc(formatBytes(info.asset_size))}</span>` : ''}
        ${info.sha256_url ? `<span class="pill-tag pill-blue">SHA-256 vérifié</span>` : ''}
      </div>
      <div style="max-height:175px;overflow-y:auto;padding:11px 13px;border-radius:10px;background:var(--bg-hover);font-size:12.5px;line-height:1.55;color:var(--text-primary);margin-bottom:14px;">
        ${notesHtml}
      </div>
      <div id="upd-modal-prog-wrap" style="display:${isDl || isInst ? 'block' : 'none'};margin-bottom:14px;">
        <div style="display:flex;justify-content:space-between;font-size:12px;margin-bottom:5px;font-variant-numeric:tabular-nums;">
          <span id="upd-modal-prog-label">${isInst ? 'Installation et redémarrage automatique...' : `${formatBytes(rec)} / ${formatBytes(tot)}${spd > 256 ? ' • ' + formatSpeed(spd) : ''}`}</span>
          <strong id="upd-modal-prog-pct" style="color:#10b981;">${isInst ? '100%' : pct.toFixed(1) + '%'}</strong>
        </div>
        <div class="upd-progress-track"><div class="upd-progress-fill" id="upd-modal-prog-fill" style="width:${isInst ? '100' : pct.toFixed(1)}%;"></div></div>
      </div>
      <div class="modal-actions" style="justify-content:space-between;flex-wrap:wrap;gap:8px;">
        <button class="btn btn-sm" id="upd-m-gh">${ic('detach', 'ic ic-sm')} Voir sur GitHub</button>
        <div style="display:flex;gap:8px;">
          <button class="btn" id="upd-m-later">Plus tard</button>
          <button class="btn btn-primary" id="upd-m-go" style="background:#10b981;border-color:#10b981;color:#fff;" ${isDl || isInst ? 'disabled' : ''}>
            ${isInst ? 'Installation...' : (isDl ? 'Téléchargement...' : 'Mettre à jour en 1 clic')}
          </button>
        </div>
      </div>
    `, (box, close) => {
      box.querySelector('#upd-m-gh').onclick = () => {
        close();
        ipc('new_tab', { url: info.html_url || (u.repo_url + '/releases') });
      };
      box.querySelector('#upd-m-later').onclick = () => {
        ipc('dismiss_update_banner');
        close();
      };
      const goBtn = box.querySelector('#upd-m-go');
      goBtn.onclick = () => {
        goBtn.disabled = true;
        goBtn.textContent = 'Téléchargement...';
        const pw = box.querySelector('#upd-modal-prog-wrap');
        if (pw) pw.style.display = 'block';
        ipc('install_update_now');
      };
    }, { persistent: false });
  }

  function renderUpdateUi() {
    const u = state.update || {};
    const info = u.available;
    const pill = document.getElementById('btn-update-pill');
    const pillTxt = document.getElementById('update-pill-text');
    const banner = document.getElementById('update-banner');
    const bTxt = document.getElementById('upd-banner-text');
    const bProg = document.getElementById('upd-banner-prog');
    const bFill = document.getElementById('upd-banner-fill');
    const bStats = document.getElementById('upd-banner-stats');
    const bNow = document.getElementById('upd-now-btn');

    const hasUpdate = !!info && ['available', 'downloading', 'installing'].includes(u.status);
    const isDl = u.status === 'downloading';
    const isInst = u.status === 'installing';
    const { rec, tot, spd, pct } = updateProgressMetrics(u);

    if (pill && pillTxt) {
      if (hasUpdate) {
        pill.classList.remove('hidden');
        pillTxt.textContent = isInst
          ? 'Installation...'
          : (isDl ? `${Math.round(pct)}%` : `Mise à jour v${info.version}`);
        pill.title = `Ferrum v${info.version} disponible sur GitHub — Cliquer pour mettre à jour en 1 clic`;
      } else {
        pill.classList.add('hidden');
      }
    }

    if (banner && bTxt && bProg && bFill && bStats && bNow) {
      const showBanner = hasUpdate && (isDl || isInst || u.dismissed_version !== info.version);
      const wasHidden = banner.classList.contains('hidden');
      banner.classList.toggle('hidden', !showBanner);
      if (showBanner) {
        bTxt.textContent = isInst
          ? `Installation de Ferrum v${info.version} et redémarrage automatique...`
          : isDl
            ? `Téléchargement de Ferrum v${info.version}...`
            : `Mise à jour Ferrum v${info.version} disponible sur GitHub !`;
        bProg.classList.toggle('hidden', !(isDl || isInst));
        if (isDl || isInst) {
          bFill.style.width = (isInst ? 100 : pct).toFixed(1) + '%';
          bStats.textContent = isInst
            ? '100%'
            : `${pct.toFixed(1)}% • ${formatBytes(rec)} / ${formatBytes(tot)}${spd > 256 ? ' • ' + formatSpeed(spd) : ''}`;
        }
        bNow.disabled = isDl || isInst;
        bNow.textContent = isInst ? 'Installation...' : (isDl ? `${Math.round(pct)}%` : 'Mettre à jour (1 clic)');
      }
      if (wasHidden !== banner.classList.contains('hidden')) {
        syncLayout();
      }
    }

    // Live-update open update modal progress without recreating DOM
    const mFill = document.getElementById('upd-modal-prog-fill');
    const mPct = document.getElementById('upd-modal-prog-pct');
    const mLbl = document.getElementById('upd-modal-prog-label');
    if (mFill && mPct && mLbl && (isDl || isInst)) {
      mFill.style.width = (isInst ? 100 : pct).toFixed(1) + '%';
      mPct.textContent = isInst ? '100%' : pct.toFixed(1) + '%';
      mLbl.textContent = isInst
        ? 'Installation et redémarrage automatique...'
        : `${formatBytes(rec)} / ${formatBytes(tot)}${spd > 256 ? ' • ' + formatSpeed(spd) : ''}`;
    }

    // Live-update About page progress bar if visible
    const aFill = document.getElementById('about-upd-fill');
    const aStats = document.getElementById('about-upd-stats');
    if (aFill && aStats && (isDl || isInst)) {
      aFill.style.width = (isInst ? 100 : pct).toFixed(1) + '%';
      aStats.textContent = isInst
        ? 'Installation et redémarrage...'
        : `${pct.toFixed(1)}% • ${formatBytes(rec)} / ${formatBytes(tot)}${spd > 256 ? ' • ' + formatSpeed(spd) : ''}`;
    }
  }

  function renderToolbar() {
    const tab = activeTab();
    if (!tab) return;

    const toolbar = document.getElementById('toolbar');
    const incBadge = document.getElementById('incognito-badge');
    const omniInput = document.getElementById('omnibox-input');
    const omniIcon = document.getElementById('omnibox-icon');
    const copyUrlBtn = document.getElementById('btn-copy-url');
    const starBtn = document.getElementById('btn-star');
    const shieldBtn = document.getElementById('btn-shield');
    const shieldCount = document.getElementById('shield-count');
    const passBtn = document.getElementById('btn-omni-pass');
    const passCount = document.getElementById('omni-pass-count');
    const zoomPill = document.getElementById('btn-zoom-pill');
    const dlBadge = document.getElementById('dl-badge');
    const sleepBadge = document.getElementById('sleep-badge');

    toolbar.classList.toggle('incognito', !!tab.is_incognito);
    incBadge.classList.toggle('hidden', !tab.is_incognito);

    if (document.activeElement !== omniInput) {
      omniInput.value = tab.url === 'ferrum://newtab' ? '' : tab.url;
    }

    if (tab.is_incognito) {
      omniIcon.innerHTML = ic('incognito', 'ic ic-sm');
      omniIcon.style.color = 'var(--incognito-accent)';
    } else if (tab.url.startsWith('https://')) {
      omniIcon.innerHTML = ic('lock', 'ic ic-sm');
      omniIcon.style.color = 'var(--success)';
      omniIcon.title = 'Connexion sécurisée HTTPS';
    } else if (tab.url.startsWith('ferrum://')) {
      omniIcon.innerHTML = ic('google', 'ic ic-sm');
      omniIcon.title = 'Recherche 100% Google';
    } else {
      omniIcon.innerHTML = ic('globe', 'ic ic-sm');
      omniIcon.style.color = 'var(--text-secondary)';
    }

    copyUrlBtn.classList.toggle('hidden', !isRealWebTab(tab));
    document.getElementById('btn-translate').classList.toggle('hidden', !isRealWebTab(tab));

    // Reload vs Stop icon & dynamic title
    const reloadBtn = document.getElementById('btn-reload');
    reloadBtn.innerHTML = tab.is_loading ? ic('close') : ic('reload');
    reloadBtn.title = tab.is_loading ? 'Arrêter le chargement' : 'Actualiser (Ctrl+R)';

    // Zoom pill
    const z = Math.round((tab.zoom || 1) * 100);
    if (z !== 100) {
      zoomPill.textContent = z + '%';
      zoomPill.classList.remove('hidden');
    } else {
      zoomPill.classList.add('hidden');
    }

    // Shield
    shieldBtn.classList.toggle('shield-on', !!state.config.adblock_enabled);
    shieldCount.textContent = state.config.adblock_enabled ? String(state.ads_blocked_tab || 0) : 'OFF';

    // Password key count
    const credsForSite = state.current_site_creds || [];
    passBtn.classList.toggle('has-creds', credsForSite.length > 0);
    passCount.textContent = credsForSite.length > 0 ? String(credsForSite.length) : '';

    // Bookmark star
    const isBm = state.bookmarks.some(b => b.url === tab.url);
    starBtn.innerHTML = isBm ? ic('starFill', 'ic ic-sm') : ic('star', 'ic ic-sm');
    starBtn.classList.toggle('bookmarked', isBm);

    // Sleeping tabs RAM badge
    const slept = state.sleeping_tabs_count || 0;
    if (slept > 0) {
      sleepBadge.textContent = String(slept);
      sleepBadge.classList.remove('hidden');
    } else {
      sleepBadge.classList.add('hidden');
    }

    // Active downloads circular progress ring & 100% ready blink (top-right icon only!)
    updateDownloadButtonRing();

    // Active PINNED extensions inside Chrome Extensions Pill (memoized — zero DOM churn on tab switches!)
    const extTopBar = document.getElementById('active-extensions-bar');
    const activeExts = state.extensions.filter(e => e.enabled && e.pinned);
    const extBadges = state.ext_badges || {};
    const openPopupId = state.active_popup_ext_id || (activeSidePanel === 'ext_card' ? activeExtCardId : null);
    const extSig = activeExts.map(e => {
      const b = extBadges[e.id];
      return `${e.id}:${e.popup_rel}:${e.icon_data_url ? 1 : 0}:${b ? b.join(',') : ''}`;
    }).join('|') + '||' + (openPopupId || '');

    if (extSig !== lastExtBarSig) {
      lastExtBarSig = extSig;
      extTopBar.innerHTML = '';

    function badgeTextContrast(bg, explicitTc) {
      if (explicitTc) return explicitTc;
      if (!bg) return '#fff';
      const s = String(bg).trim().toLowerCase();
      if (s === '#f1f3f4' || s === '#fff' || s === '#ffffff' || s === 'white' || s === '#e8eaed') return '#1f1f1f';
      const hex = s.match(/^#([0-9a-f]{6})$/);
      if (hex) {
        const n = parseInt(hex[1], 16);
        const lum = 0.299 * ((n >> 16) & 255) + 0.587 * ((n >> 8) & 255) + 0.114 * (n & 255);
        return lum > 168 ? '#1f1f1f' : '#ffffff';
      }
      const rgb = s.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/);
      if (rgb) {
        const lum = 0.299 * (+rgb[1]) + 0.587 * (+rgb[2]) + 0.114 * (+rgb[3]);
        return lum > 168 ? '#1f1f1f' : '#ffffff';
      }
      return '#ffffff';
    }

    activeExts.forEach(ext => {
      const btn = document.createElement('button');
      const badgeEntry = extBadges[ext.id];
      const badgeTxt = badgeEntry && badgeEntry[0] ? String(badgeEntry[0]).slice(0, 4) : '';
      const badgeCol = badgeEntry && badgeEntry[1] ? badgeEntry[1] : '';
      const badgeTc = badgeTextContrast(badgeCol, badgeEntry && badgeEntry[2] ? badgeEntry[2] : '');
      const isLightBg = badgeTc === '#1f1f1f';
      btn.className = 'ext-top-btn'
        + (openPopupId === ext.id ? ' active' : '')
        + (badgeTxt ? ' has-badge' : '');
      btn.dataset.extId = ext.id;
      btn.title = ext.name + '\nClic gauche : ouvrir / activer l\'extension • Clic droit : options rapides';
      const iconMarkup = ext.icon_data_url
        ? `<img src="${esc(ext.icon_data_url)}" onerror="this.style.display='none'" />`
        : ic(ext.icon || 'puzzle', 'ic ic-sm');
      const badgeStyle = (badgeCol ? 'background:' + esc(badgeCol) + ';' : '')
        + 'color:' + esc(badgeTc) + ';'
        + (isLightBg ? 'border:1px solid rgba(0,0,0,0.16);' : '');
      const badgeMarkup = badgeTxt
        ? `<span class="ext-live-badge" style="${badgeStyle}">${esc(badgeTxt)}</span>`
        : '';
      btn.innerHTML = iconMarkup + badgeMarkup;

      btn.onclick = (e) => {
        e.stopPropagation();
        const hasNativePopup = !ext.builtin && !!(ext.popup_rel || ext.popup_path);
        if (hasNativePopup) {
          // 2nd click on the SAME extension icon closes its floating Chrome popup immediately!
          if (state.active_popup_ext_id === ext.id) {
            ipc('close_extension_popup_panel');
            return;
          }
          // Measure button position BEFORE closeSidePanel() (which may re-render toolbar and detach btn!)
          const btnRect = btn.getBoundingClientRect();
          const headerH = Math.ceil(document.getElementById('chrome-header').getBoundingClientRect().height);
          const anchorX = Math.round(btnRect.right > 20 ? btnRect.right : window.innerWidth - 96);
          const anchorY = Math.max(headerH + 4, Math.round((btnRect.bottom > 20 ? btnRect.bottom : headerH) + 6));
          // Close any open side panel so the floating Chrome popup renders cleanly over the webpage!
          if (activeSidePanel) closeSidePanel();
          // Clean initial size — the popup auto-sizer immediately adapts to each extension's exact natural size!
          const popW = Math.min(360, Math.max(240, window.innerWidth - 24));
          const popH = Math.min(420, Math.max(220, window.innerHeight - headerH - 18));
          const popX = Math.max(12, Math.min(anchorX - popW, window.innerWidth - popW - 12));
          ipc('open_extension_popup_panel', {
            id: ext.id,
            x: popX,
            y: anchorY,
            w: popW,
            h: popH,
            anchor_x: anchorX,
            anchor_y: anchorY,
            floating: true
          });
          return;
        }

        // Custom Chrome extensions without default_popup (e.g. Widilo!) use chrome.action.onClicked(tab)!
        if (!ext.builtin) {
          if (activeSidePanel) closeSidePanel();
          ipc('trigger_extension_action', { id: ext.id });
          return;
        }

        // Built-in Ferrum extensions (Translate, Shield) open their sleek card
        if (activeSidePanel === 'ext_card' && activeExtCardId === ext.id) {
          activeExtCardId = null;
          closeSidePanel();
          return;
        }
        ipc('close_extension_popup_panel');
        activeExtCardId = ext.id;
        if (activeSidePanel === 'ext_card') {
          renderToolbar();
          renderSidePanel();
        } else {
          openSidePanel('ext_card');
        }
      };
      btn.oncontextmenu = (e) => {
        e.preventDefault();
        ipc('close_extension_popup_panel');
        openExtensionTopBar(ext);
      };
      extTopBar.appendChild(btn);
    });
    } // end extSig memoized rebuild

    // Chrome Profile Avatar button (memoized — zero image flicker on tab switches!)
    const profBtn = document.getElementById('btn-profile');
    const ap = state.active_profile || {
      name: state.config.profile_name || 'Mon Profil',
      email: state.config.profile_email || '',
      avatar_url: state.config.profile_avatar_data_url || '',
      color: '#1a73e8'
    };
    const profSig = `${ap.name}|${ap.email}|${ap.color}|${ap.avatar_url ? ap.avatar_url.length : 0}`;
    if (profSig !== lastProfileSig) {
      lastProfileSig = profSig;
      const initial = ((ap.name || 'F').trim()[0] || 'F').toUpperCase();
      profBtn.style.background = ap.color || 'var(--accent-solid)';
      if (ap.avatar_url) {
        profBtn.innerHTML = `<img src="${esc(ap.avatar_url)}" alt="Profil" referrerpolicy="no-referrer" onerror="this.parentElement.textContent='${esc(initial)}'" />`;
      } else {
        profBtn.textContent = initial;
      }
      profBtn.title = (ap.name || 'Mon Profil') + (ap.email ? '\n' + ap.email : '\nCliquer pour changer de profil Google');
    }

    // Show Chrome Web Store 1-click install banner when visiting an extension detail page
    updateChromeWebStoreBanner(tab);

    // Active side panel highlight on toolbar buttons
    document.getElementById('btn-passwords').classList.toggle('active', activeSidePanel === 'passwords');
    document.getElementById('btn-extensions').classList.toggle('active', activeSidePanel === 'extensions');
    document.getElementById('btn-downloads').classList.toggle('active', activeSidePanel === 'downloads');
    document.getElementById('btn-notes').classList.toggle('active', activeSidePanel === 'notes');
    document.getElementById('btn-menu').classList.toggle('active', activeSidePanel === 'menu');

    // Bookmarks bar (auto-packs excess bookmarks cleanly into a Folder button so nothing clips!)
    renderBookmarksBar();
  }

  function renderBookmarksBar(force) {
    if (dragBmState && dragBmState.moved) return;
    const bmBar = document.getElementById('bookmarks-bar');
    if (!bmBar) return;
    const showBar = !!state.config.show_bookmarks_bar;
    bmBar.classList.toggle('hidden', !showBar);
    const barBms = showBar ? state.bookmarks.filter(b => b.on_bar) : [];
    const barWidth = bmBar.clientWidth || window.innerWidth || 1200;
    const bmSig = `${showBar ? 1 : 0}|${barWidth}|${activeSidePanel === 'bookmarks' ? 'b' : (activeSidePanel === 'bm_overflow' ? 'o' : '')}|`
      + barBms.map(b => `${b.id}:${b.title}:${b.url}`).join('|');
    if (!force && bmSig === lastBookmarksSig) return;
    lastBookmarksSig = bmSig;

    bmBar.innerHTML = '';
    overflowBookmarks = [];
    if (!showBar) return;
    // Full budget without overflow folder: padding (20) + '+' button (34) + 'Favoris' button (86)
    const fullBudget = Math.max(180, barWidth - 144);
    // Budget when 'Plus (N)' folder button (~108px) is also needed
    const folderBudget = Math.max(140, fullBudget - 112);
    let usedWidth = 0;
    let overflowStart = -1;
    const placed = [];

    // Batch DOM creation in 1 DocumentFragment + 1 single layout read pass (eliminates 15x Frame-1 layout thrashing!)
    const maxCandidates = Math.min(barBms.length, 26);
    const frag = document.createDocumentFragment();
    const candidates = [];
    for (let i = 0; i < maxCandidates; i++) {
      const b = barBms[i];
      const btn = document.createElement('button');
      btn.className = 'bm-item bm-draggable';
      btn.dataset.bmId = b.id;
      btn.title = b.title + '\nGlisser pour déplacer • Clic droit pour renommer ou modifier';
      const favImg = faviconImgHtml(b.url, b.title, 14);
      btn.innerHTML = `${favImg || ic('star', 'ic ic-sm')}<span>${esc(b.title)}</span>`;
      btn.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        dragBmState = {
          bmId: b.id,
          el: btn,
          startX: e.clientX,
          startY: e.clientY,
          moved: false,
          reordered: false,
          dropIntoFolder: false
        };
      });
      btn.onclick = () => {
        if (window.__ferrumJustDraggedBm) {
          window.__ferrumJustDraggedBm = false;
          return;
        }
        hideTabContextBar();
        ipc('navigate', { input: b.url });
      };
      btn.onauxclick = (e) => { if (e.button === 1) ipc('new_tab', { url: b.url }); };
      btn.oncontextmenu = (e) => { e.preventDefault(); openBookmarkContextBar(b); };
      frag.appendChild(btn);
      candidates.push(btn);
    }
    bmBar.appendChild(frag);

    // Single synchronous read pass (0 interleaved writes!)
    const widths = candidates.map(btn => btn.offsetWidth + 3);
    let visibleCount = candidates.length;
    for (let i = 0; i < candidates.length; i++) {
      const w = widths[i];
      if (usedWidth + w > fullBudget && i > 0) {
        overflowStart = i;
        visibleCount = i;
        break;
      }
      usedWidth += w;
    }
    if (overflowStart < 0 && maxCandidates < barBms.length) {
      overflowStart = maxCandidates;
    }
    if (overflowStart >= 0) {
      while (visibleCount > 1 && usedWidth > folderBudget) {
        visibleCount--;
        usedWidth -= widths[visibleCount];
        overflowStart = visibleCount;
      }
      for (let i = visibleCount; i < candidates.length; i++) {
        candidates[i].remove();
      }
    }

    if (overflowStart >= 0) {
      overflowBookmarks = barBms.slice(overflowStart);
      const folderBtn = document.createElement('button');
      folderBtn.className = 'bm-item bm-folder-btn' + (activeSidePanel === 'bm_overflow' ? ' active' : '');
      folderBtn.title = `Afficher les ${overflowBookmarks.length} autres favoris`;
      folderBtn.innerHTML = `${ic('folder', 'ic ic-sm')}<span>Plus (${overflowBookmarks.length})</span>`;
      folderBtn.onclick = () => openSidePanel('bm_overflow');
      bmBar.appendChild(folderBtn);
    }

    const addBmBtn = document.createElement('button');
    addBmBtn.className = 'bm-item';
    addBmBtn.title = 'Ajouter un favori';
    addBmBtn.style.color = 'var(--text-secondary)';
    addBmBtn.innerHTML = ic('plus', 'ic ic-sm');
    addBmBtn.onclick = () => openBookmarkModal(null);
    bmBar.appendChild(addBmBtn);

    const allBtn = document.createElement('button');
    allBtn.className = 'bm-item' + (activeSidePanel === 'bookmarks' ? ' active' : '');
    allBtn.style.marginLeft = 'auto';
    allBtn.style.color = activeSidePanel === 'bookmarks' ? 'var(--accent)' : 'var(--text-secondary)';
    allBtn.title = 'Afficher / masquer vos favoris sans quitter la page';
    allBtn.innerHTML = `${ic('bookmark', 'ic ic-sm')}<span>Favoris</span>`;
    allBtn.onclick = () => {
      if (activeSidePanel === 'bookmarks') closeSidePanel();
      else openSidePanel('bookmarks');
    };
    bmBar.appendChild(allBtn);
  }

  // =========================================================================
  // OMNIBOX LIVE GOOGLE SUGGESTIONS
  // =========================================================================
  function hideSuggestions() {
    suggestions = [];
    selectedSugIndex = -1;
    document.getElementById('omnibox-dropdown').classList.add('hidden');
    const tsBtnEl = document.getElementById('btn-tab-search');
    if (tsBtnEl) tsBtnEl.classList.toggle('active', !!state.tab_search_open);
    syncLayout();
  }

  function renderSuggestions() {
    const dd = document.getElementById('omnibox-dropdown');
    if (!suggestions.length) {
      dd.classList.add('hidden');
      const tsBtnEl = document.getElementById('btn-tab-search');
    if (tsBtnEl) tsBtnEl.classList.toggle('active', !!state.tab_search_open);
    syncLayout();
      return;
    }
    dd.classList.remove('hidden');
    dd.innerHTML = '';
    suggestions.forEach((s, idx) => {
      const row = document.createElement('div');
      row.className = 'sug-item' + (idx === selectedSugIndex ? ' selected' : '');
      const iconName = { google: 'google', bookmark: 'star', history: 'history', url: 'globe', internal: 'bolt' }[s.kind] || 'search';
      const tagMap = { google: 'Google', bookmark: 'Favori', history: 'Historique', url: 'Site', internal: 'Ferrum' };
      row.innerHTML = `
        <div class="sug-icon">${ic(iconName, 'ic ic-sm')}</div>
        <div class="sug-main">
          <span class="sug-text">${esc(s.text)}</span>
          ${s.subtitle ? `<span class="sug-sub">— ${esc(s.subtitle)}</span>` : ''}
        </div>
        <span class="sug-tag">${tagMap[s.kind] || 'Google'}</span>
      `;
      row.onmousedown = (e) => {
        e.preventDefault();
        hideSuggestions();
        document.getElementById('omnibox-input').blur();
        ipc('navigate', { input: s.url || s.text });
      };
      dd.appendChild(row);
    });
    const tsBtnEl = document.getElementById('btn-tab-search');
    if (tsBtnEl) tsBtnEl.classList.toggle('active', !!state.tab_search_open);
    syncLayout();
  }

  // =========================================================================
  // FLAGSHIP SMART MENU & SIDE PANEL (Inspired by Reference Screenshot!)
  // =========================================================================
  function openSidePanel(panelName) {
    if (activeSidePanel === panelName) {
      closeSidePanel();
      return;
    }
    if (panelName === 'downloads') {
      dlReadyUnseen = false;
    }
    if (panelName !== 'ext_card') {
      activeExtCardId = null;
      ipc('close_extension_popup_panel');
    }
    activeSidePanel = panelName;
    document.getElementById('side-panel').classList.remove('hidden');
    renderToolbar();
    renderSidePanel();
    syncLayout(true);
  }

  function closeSidePanel() {
    activeSidePanel = null;
    activeExtCardId = null;
    ipc('close_extension_popup_panel');
    document.getElementById('side-panel').classList.add('hidden');
    renderToolbar();
    syncLayout(true);
  }

  function renderSidePanel() {
    if (!activeSidePanel) return;
    const titles = {
      menu: `${ic('monitor')} ${esc(t('menuTitle'))}`,
      tabs: `${ic('search')} ${esc(t('tabSearch'))}`,
      profile: `${ic('settings')} ${esc(t('profileAccount'))}`,
      ext_card: `${ic('puzzle')} Extension`,
      passwords: `${ic('key')} ${esc(t('passwords'))}`,
      extensions: `${ic('puzzle')} ${esc(t('extensions'))}`,
      downloads: `${ic('download')} ${esc(t('downloads'))}`,
      bookmarks: `${ic('bookmark')} ${esc(t('bookmarks'))}`,
      bm_overflow: `${ic('folder')} ${esc(t('otherBookmarks'))}`,
      notes: `${ic('note')} ${esc(t('notes'))}`
    };
    document.getElementById('sp-panel-title').innerHTML = titles[activeSidePanel] || 'Menu';
    document.querySelectorAll('.sp-tab-btn').forEach(b => {
      b.classList.toggle('active', b.dataset.panel === activeSidePanel);
    });

    const box = document.getElementById('side-panel-content');
    const tab = activeTab();
    const isWeb = isRealWebTab(tab);
    const zoomPct = Math.round(((tab && tab.zoom) || 1) * 100);

    if (activeSidePanel === 'menu') {
      box.innerHTML = `
        <button class="menu-item" id="m-default">
          <span class="menu-item-left">${ic('monitor')}<span>${esc(t('setDefault'))}</span></span>
        </button>
        <button class="menu-item" id="m-ram">
          <span class="menu-item-left">${ic('bolt')}<span>${esc(t('ramOpt'))}</span></span>
          <span class="menu-badge menu-badge-green">${esc(t('fastTag'))}</span>
        </button>
        <button class="menu-item" id="m-gaming">
          <span class="menu-item-left">${ic('moon')}<span>${esc(t('gamingMode'))}</span></span>
          <span class="menu-badge ${state.config.gaming_eco_mode !== false ? 'menu-badge-green' : ''}">${state.config.gaming_eco_mode !== false ? esc(t('activeTag')) : 'OFF'}</span>
        </button>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-newtab">
          <span class="menu-item-left">${ic('newTab')}<span>${esc(t('newTab'))}</span></span>
          <span class="menu-kbd">Ctrl+T</span>
        </button>
        <button class="menu-item" id="m-newwin">
          <span class="menu-item-left">${ic('newWindow')}<span>${esc(t('newWin'))}</span></span>
          <span class="menu-kbd">Ctrl+N</span>
        </button>
        <button class="menu-item" id="m-incog">
          <span class="menu-item-left">${ic('incognito')}<span>${esc(t('newIncog'))}</span></span>
          <span class="menu-kbd">Ctrl+Maj+N</span>
        </button>
        <button class="menu-item" id="m-detach">
          <span class="menu-item-left">${ic('detach')}<span>${esc(t('detachTab'))}</span></span>
          <span class="menu-kbd">Alt+D</span>
        </button>
        <button class="menu-item" id="m-reopen" ${state.closed_tabs_count === 0 ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('reopen')}<span>${esc(t('reopenTab'))}</span></span>
          <span class="menu-kbd">Ctrl+Maj+T</span>
        </button>

        <div class="menu-divider"></div>

        <div class="menu-zoom-row">
          <span class="menu-item-left">${ic('zoomIn')}<span>Zoom</span></span>
          <div class="menu-zoom-controls">
            <button class="zoom-step-btn" id="m-z-out" title="-">${ic('minus', 'ic ic-sm')}</button>
            <span class="zoom-pct" id="m-z-reset" title="100%">${zoomPct}%</span>
            <button class="zoom-step-btn" id="m-z-in" title="+">${ic('plus', 'ic ic-sm')}</button>
            <span class="zoom-divider"></span>
            <button class="zoom-step-btn" id="m-fullscreen" title="F11">${ic('fullscreen', 'ic ic-sm')}</button>
          </div>
        </div>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-bm">
          <span class="menu-item-left">${ic('bookmark')}<span>${esc(t('bookmarksMenu'))}</span></span>
          <span class="menu-chevron">${ic('chevron', 'ic ic-sm')}</span>
        </button>
        <button class="menu-item" id="m-dl">
          <span class="menu-item-left">${ic('download')}<span>${esc(t('downloads'))}</span></span>
          <span class="menu-kbd">Ctrl+J</span>
        </button>
        <button class="menu-item" id="m-hist">
          <span class="menu-item-left">${ic('history')}<span>${esc(t('history'))}</span></span>
          <span class="menu-chevron">${ic('chevron', 'ic ic-sm')}</span>
        </button>
        <button class="menu-item" id="m-pass">
          <span class="menu-item-left">${ic('key')}<span>${esc(t('passwordsMenu'))}</span></span>
          <span class="menu-badge menu-badge-blue">${state.credentials.length}</span>
        </button>
        <button class="menu-item" id="m-ext">
          <span class="menu-item-left">${ic('puzzle')}<span>${esc(t('extensions'))}</span></span>
          <span class="menu-chevron">${ic('chevron', 'ic ic-sm')}</span>
        </button>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-shield">
          <span class="menu-item-left">${ic('shield')}<span>${esc(t('shield'))}</span></span>
          <span class="menu-badge ${state.config.adblock_enabled ? 'menu-badge-green' : ''}">${state.config.adblock_enabled ? esc(t('activeTag')) : 'OFF'}</span>
        </button>
        <button class="menu-item" id="m-clear">
          <span class="menu-item-left">${ic('flame')}<span>${esc(t('clearData'))}</span></span>
          <span class="menu-kbd">Ctrl+Maj+Suppr</span>
        </button>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-find" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('search')}<span>${esc(t('findInPage'))}</span></span>
          <span class="menu-kbd">Ctrl+F</span>
        </button>
        <button class="menu-item" id="m-share" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('share')}<span>${esc(t('share'))}</span></span>
        </button>
        <button class="menu-item" id="m-qr" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('monitor')}<span>${esc(t('qrCode'))}</span></span>
        </button>
        <button class="menu-item" id="m-translate" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('translate')}<span>${esc(t('translatePage'))}</span></span>
          <span class="menu-kbd">Alt+T</span>
        </button>
        <button class="menu-item" id="m-reader" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('book')}<span>${esc(t('readerMode'))}</span></span>
        </button>
        <button class="menu-item" id="m-print" ${!isWeb ? 'disabled' : ''}>
          <span class="menu-item-left">${ic('print')}<span>${esc(t('print'))}</span></span>
          <span class="menu-kbd">Ctrl+P</span>
        </button>
        <button class="menu-item" id="m-dev">
          <span class="menu-item-left">${ic('code')}<span>${esc(t('devtools'))}</span></span>
          <span class="menu-kbd">F12</span>
        </button>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-import">
          <span class="menu-item-left">${ic('download')}<span>${esc(t('importBrowsers'))}</span></span>
          <span class="menu-badge menu-badge-blue">${esc(t('oneClick'))}</span>
        </button>
        <button class="menu-item" id="m-welcome">
          <span class="menu-item-left">${ic('bolt')}<span>${esc(t('welcomeGuide'))}</span></span>
        </button>
        <button class="menu-item" id="m-about">
          <span class="menu-item-left">${ic('info')}<span>${esc(t('aboutFerrum'))}</span></span>
        </button>
        <button class="menu-item" id="m-settings">
          <span class="menu-item-left">${ic('settings')}<span>${esc(t('settings'))}</span></span>
        </button>

        <div class="menu-divider"></div>

        <button class="menu-item" id="m-quit">
          <span class="menu-item-left">${ic('close')}<span>${esc(t('quit'))}</span></span>
          <span class="menu-kbd">Ctrl+Maj+Q</span>
        </button>
      `;

      box.querySelector('#m-default').onclick = () => { ipc('open_default_apps'); closeSidePanel(); };
      box.querySelector('#m-ram').onclick = () => { ipc('hibernate_inactive'); closeSidePanel(); };
      box.querySelector('#m-gaming').onclick = () => {
        const next = state.config.gaming_eco_mode === false;
        ipc('update_config', { patch: { gaming_eco_mode: next } });
        showToast(next ? 'Mode Jeu activé (CPU/GPU/RAM libérés en arrière-plan)' : 'Mode Jeu désactivé');
      };
      box.querySelector('#m-newtab').onclick = () => { ipc('new_tab', {}); closeSidePanel(); };
      box.querySelector('#m-newwin').onclick = () => { ipc('new_window', {}); closeSidePanel(); };
      box.querySelector('#m-incog').onclick = () => { ipc('new_window', { incognito: true }); closeSidePanel(); };
      box.querySelector('#m-detach').onclick = () => { if (tab) ipc('detach_tab', { id: tab.id }); closeSidePanel(); };
      box.querySelector('#m-reopen').onclick = () => { ipc('reopen_tab'); closeSidePanel(); };
      box.querySelector('#m-z-out').onclick = () => ipc('zoom', { delta: -0.1 });
      box.querySelector('#m-z-in').onclick = () => ipc('zoom', { delta: 0.1 });
      box.querySelector('#m-z-reset').onclick = () => ipc('zoom', { delta: 0 });
      box.querySelector('#m-fullscreen').onclick = () => { closeSidePanel(); ipc('win_fullscreen'); };
      box.querySelector('#m-bm').onclick = () => { ipc('new_tab', { url: 'ferrum://bookmarks' }); closeSidePanel(); };
      box.querySelector('#m-dl').onclick = () => { ipc('new_tab', { url: 'ferrum://downloads' }); closeSidePanel(); };
      box.querySelector('#m-hist').onclick = () => { ipc('new_tab', { url: 'ferrum://history' }); closeSidePanel(); };
      box.querySelector('#m-pass').onclick = () => { ipc('new_tab', { url: 'ferrum://passwords' }); closeSidePanel(); };
      box.querySelector('#m-ext').onclick = () => { ipc('new_tab', { url: 'ferrum://extensions' }); closeSidePanel(); };
      box.querySelector('#m-shield').onclick = () => ipc('update_config', { patch: { adblock_enabled: !state.config.adblock_enabled } });
      box.querySelector('#m-clear').onclick = () => { ipc('clear_browsing_data'); closeSidePanel(); };
      box.querySelector('#m-find').onclick = () => { closeSidePanel(); toggleFindBar(true); };
      box.querySelector('#m-share').onclick = () => { if (tab) copyText(tab.url, 'Lien copié !'); closeSidePanel(); };
      box.querySelector('#m-qr').onclick = () => { closeSidePanel(); if (tab) openQrCodeModal(tab.url); };
      box.querySelector('#m-translate').onclick = () => { closeSidePanel(); ipc('translate_page', { lang: uiLang() }); };
      box.querySelector('#m-reader').onclick = () => { ipc('toggle_reader'); closeSidePanel(); };
      box.querySelector('#m-print').onclick = () => { ipc('print_page'); closeSidePanel(); };
      box.querySelector('#m-dev').onclick = () => { ipc('open_devtools'); closeSidePanel(); };
      box.querySelector('#m-import').onclick = () => { settingsTab = 'import'; ipc('new_tab', { url: 'ferrum://settings' }); closeSidePanel(); };
      box.querySelector('#m-welcome').onclick = () => { welcomeStep = 0; ipc('new_tab', { url: 'ferrum://welcome' }); closeSidePanel(); };
      box.querySelector('#m-about').onclick = () => { ipc('new_tab', { url: 'ferrum://about' }); closeSidePanel(); };
      box.querySelector('#m-settings').onclick = () => { ipc('new_tab', { url: 'ferrum://settings' }); closeSidePanel(); };
      box.querySelector('#m-quit').onclick = () => ipc('win_close');
    }
    else if (activeSidePanel === 'passwords') {
      if (state.vault_locked) {
        box.innerHTML = `
          <div class="card" style="text-align:center;padding:22px 14px;">
            <div style="width:44px;height:44px;margin:0 auto 10px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;">${ic('lock', 'ic ic-lg')}</div>
            <div style="font-size:14.5px;font-weight:600;margin-bottom:4px;">Coffre verrouillé</div>
            <div style="font-size:12px;color:var(--text-secondary);margin-bottom:14px;line-height:1.45;">Protection Anti-Piratage active. Entre ton mot de passe maître pour déchiffrer tes identifiants en mémoire.</div>
            <input class="input-field" id="sp-unlock-inp" type="password" placeholder="Mot de passe maître..." style="margin-bottom:10px;" />
            <button class="btn btn-primary" id="sp-unlock-btn" style="width:100%;">Déverrouiller</button>
          </div>
        `;
        const uInp = box.querySelector('#sp-unlock-inp');
        const doUnlock = () => { if (uInp.value) ipc('vault_unlock', { passphrase: uInp.value }); };
        box.querySelector('#sp-unlock-btn').onclick = doUnlock;
        uInp.onkeydown = (e) => { if (e.key === 'Enter') doUnlock(); };
        setTimeout(() => uInp.focus(), 30);
        return;
      }
      const siteCreds = state.current_site_creds || [];
      box.innerHTML = `
        <div style="display:flex;gap:6px;margin-bottom:10px;">
          <button class="btn btn-primary btn-sm" id="sp-open-vault" style="flex:1;">Coffre complet</button>
          <button class="btn btn-sm" id="sp-add-cred">${ic('plus', 'ic ic-sm')} Ajouter</button>
          ${state.vault_has_master
            ? `<button class="btn btn-sm" id="sp-lock-vault" title="Verrouiller le coffre">${ic('lock', 'ic ic-sm')}</button>`
            : `<button class="btn btn-sm" id="sp-set-master" title="Activer protection Anti-Piratage">${ic('shield', 'ic ic-sm')}</button>`}
        </div>
        ${siteCreds.length > 0 ? `
          <div style="font-size:11px;color:var(--accent);font-weight:600;letter-spacing:0.4px;margin-bottom:7px;">CONNEXION RAPIDE POUR CE SITE</div>
          ${siteCreds.map(c => `
            <div class="list-row" style="border-color:var(--accent);">
              <div class="list-main">
                <div class="list-title">${esc(c.username)}</div>
                <div class="list-sub">${esc(c.domain)}</div>
              </div>
              <button class="btn btn-primary btn-sm sp-fill-btn" data-id="${esc(c.id)}">Remplir</button>
            </div>
          `).join('')}
          <div class="menu-divider"></div>
        ` : `<div style="font-size:12px;color:var(--text-secondary);margin-bottom:12px;line-height:1.45;">Aucun identifiant enregistré pour cette page. Connecte-toi et Ferrum te proposera de le sauvegarder en 1 clic.</div>`}

        <div class="card" style="padding:11px;">
          <div style="font-size:12px;font-weight:600;margin-bottom:7px;">Générateur de mot de passe fort</div>
          <div style="display:flex;gap:5px;">
            <input class="input-field" id="sp-gen-pw" readonly value="${esc(lastGeneratedPw)}" placeholder="Générer un mot de passe..." style="height:29px;font-family:monospace;font-size:12px;" />
            <button class="btn btn-sm" id="sp-gen-btn" title="Générer">${ic('reload', 'ic ic-sm')}</button>
            <button class="btn btn-sm" id="sp-gen-copy" title="Copier">${ic('copy', 'ic ic-sm')}</button>
          </div>
        </div>

        <input class="input-field" id="sp-pass-search" placeholder="Rechercher (${state.credentials.length} comptes)..." style="margin-bottom:9px;height:31px;" />
        <div id="sp-pass-list"></div>
      `;
      box.querySelector('#sp-open-vault').onclick = () => { ipc('new_tab', { url: 'ferrum://passwords' }); closeSidePanel(); };
      box.querySelector('#sp-add-cred').onclick = () => openCredentialModal(null, tab ? tab.url : '');
      const lockBtn = box.querySelector('#sp-lock-vault');
      if (lockBtn) lockBtn.onclick = () => ipc('vault_lock');
      const setMasterBtn = box.querySelector('#sp-set-master');
      if (setMasterBtn) setMasterBtn.onclick = () => openMasterPasswordModal();
      box.querySelectorAll('.sp-fill-btn').forEach(btn => {
        btn.onclick = () => {
          ipc('autofill_credential', { id: btn.dataset.id });
          showToast('Identifiants remplis !');
        };
      });
      box.querySelector('#sp-gen-btn').onclick = () => ipc('generate_password', { length: 18, symbols: true, numbers: true });
      box.querySelector('#sp-gen-copy').onclick = () => {
        const val = box.querySelector('#sp-gen-pw').value;
        if (val) copyText(val, 'Mot de passe copié');
      };
      const renderMini = (q = '') => {
        const listEl = box.querySelector('#sp-pass-list');
        const ql = q.toLowerCase();
        const items = state.credentials.filter(c => !ql || c.domain.toLowerCase().includes(ql) || c.username.toLowerCase().includes(ql));
        listEl.innerHTML = items.slice(0, 25).map(c => `
          <div class="list-row">
            <div class="list-main">
              <div class="list-title">${esc(c.domain)}</div>
              <div class="list-sub">${esc(c.username)}</div>
            </div>
            <div class="list-actions">
              <button class="btn btn-sm sp-cp-p" data-val="${esc(c.password)}" title="Copier mot de passe">${ic('copy', 'ic ic-sm')}</button>
            </div>
          </div>
        `).join('') || '<div style="color:var(--text-secondary);text-align:center;padding:16px;font-size:12px;">Aucun compte.</div>';
        listEl.querySelectorAll('.sp-cp-p').forEach(b => b.onclick = () => copyText(b.dataset.val, 'Mot de passe copié'));
      };
      renderMini();
      box.querySelector('#sp-pass-search').oninput = (e) => renderMini(e.target.value);
    }
    else if (activeSidePanel === 'tabs') {
      const closed = state.closed_tabs || [];
      box.innerHTML = `
        <div style="display:flex;align-items:center;gap:8px;margin-bottom:12px;">
          <input class="input-field" id="ts-search" placeholder="Rechercher dans les onglets (Ctrl+Maj+A)..." autofocus />
        </div>
        <div id="ts-results"></div>
      `;
      const drawTabSearch = (q = '') => {
        const ql = q.toLowerCase();
        const openMatches = state.tabs.filter(t => !ql || t.title.toLowerCase().includes(ql) || t.url.toLowerCase().includes(ql));
        const closedMatches = closed.filter(c => !ql || c.title.toLowerCase().includes(ql) || c.url.toLowerCase().includes(ql));
        const res = box.querySelector('#ts-results');
        res.innerHTML = `
          <div style="font-size:11.5px;font-weight:600;color:var(--text-secondary);margin:4px 0 8px;">Onglets ouverts (${openMatches.length})</div>
          ${openMatches.map(t => {
            const favImg = faviconImgHtml(t.url, t.title, 16, 'width:16px;height:16px;');
            return `
              <div class="list-row ts-open-row" data-id="${t.id}" style="cursor:pointer;${t.id === state.active_tab_id ? 'border-color:var(--accent);' : ''}">
                <div class="ext-icon" style="width:28px;height:28px;">${favImg || internalIcon(t.url)}</div>
                <div class="list-main">
                  <div class="list-title">${esc(t.title)}</div>
                  <div class="list-sub">${esc(domainOf(t.url) || t.url)}</div>
                </div>
                <button class="icon-btn ts-close-btn" data-id="${t.id}" title="Fermer" style="width:24px;height:24px;">${ic('close', 'ic ic-sm')}</button>
              </div>
            `;
          }).join('')}

          <div style="font-size:11.5px;font-weight:600;color:var(--text-secondary);margin:14px 0 8px;">Récemment fermés (${closedMatches.length})</div>
          ${closedMatches.length ? closedMatches.map(c => {
            const favImg = faviconImgHtml(c.url, c.title, 16, 'width:16px;height:16px;');
            return `
              <div class="list-row ts-closed-row" data-url="${esc(c.url)}" style="cursor:pointer;">
                <div class="ext-icon" style="width:28px;height:28px;">${favImg || ic('globe', 'ic ic-sm')}</div>
                <div class="list-main">
                  <div class="list-title">${esc(c.title || domainOf(c.url))}</div>
                  <div class="list-sub">${esc(domainOf(c.url))} • ${esc(relativeTime(c.closed_at))}</div>
                </div>
              </div>
            `;
          }).join('') : '<div style="font-size:12px;color:var(--text-secondary);padding:8px 4px;">Aucun onglet fermé récemment.</div>'}
        `;
        res.querySelectorAll('.ts-open-row').forEach(r => r.onclick = (e) => {
          if (e.target.closest('.ts-close-btn')) return;
          ipc('switch_tab', { id: Number(r.dataset.id) });
          closeSidePanel();
        });
        res.querySelectorAll('.ts-close-btn').forEach(b => b.onclick = (e) => {
          e.stopPropagation();
          ipc('close_tab', { id: Number(b.dataset.id) });
        });
        res.querySelectorAll('.ts-closed-row').forEach(r => r.onclick = () => {
          ipc('reopen_closed_url', { url: r.dataset.url });
          closeSidePanel();
        });
      };
      drawTabSearch();
      const sInp = box.querySelector('#ts-search');
      sInp.oninput = (e) => drawTabSearch(e.target.value);
      setTimeout(() => sInp.focus(), 30);
    }
    else if (activeSidePanel === 'profile') {
      const ap = state.active_profile || {
        id: state.active_profile_id || 'default',
        name: state.config.profile_name || 'Mon Profil',
        email: state.config.profile_email || '',
        avatar_url: state.config.profile_avatar_data_url || '',
        color: '#1a73e8'
      };
      const otherProfiles = (state.profiles || []).filter(p => p.id !== ap.id);
      const initial = ((ap.name || 'F').trim()[0] || 'F').toUpperCase();
      box.innerHTML = `
        <div class="card" style="text-align:center;padding:18px 14px;">
          <div id="prof-avatar-click" title="Cliquer pour changer la photo" style="width:66px;height:66px;margin:0 auto 10px;border-radius:50%;background:${esc(ap.color || 'var(--accent-solid)')};color:#fff;font-size:25px;font-weight:700;display:flex;align-items:center;justify-content:center;overflow:hidden;cursor:pointer;border:2.5px solid var(--accent);">
            ${ap.avatar_url ? `<img src="${esc(ap.avatar_url)}" referrerpolicy="no-referrer" style="width:100%;height:100%;object-fit:cover;" onerror="this.parentElement.textContent='${esc(initial)}'" />` : initial}
          </div>
          <div style="font-size:15.5px;font-weight:600;">${esc(ap.name || 'Mon Profil')}</div>
          <div style="font-size:12px;color:var(--text-secondary);margin-top:2px;">
            ${ap.email ? esc(ap.email) : 'Connecte-toi sur Google pour synchroniser ce profil'}
          </div>
          <div style="display:flex;gap:6px;justify-content:center;margin-top:11px;flex-wrap:wrap;">
            ${!ap.email ? `<button class="btn btn-primary btn-sm" id="prof-signin-google">${ic('google', 'ic ic-sm')} Connexion Google</button>` : ''}
            <button class="btn btn-sm" id="prof-edit-btn">${ic('edit', 'ic ic-sm')} Modifier</button>
          </div>
        </div>

        <div style="font-size:11px;font-weight:600;color:var(--text-secondary);letter-spacing:0.4px;margin:8px 4px 7px;">
          PROFILS GOOGLE — CHANGER EN 1 CLIC
        </div>
        ${otherProfiles.length ? otherProfiles.map(p => {
          const pi = ((p.name || 'G').trim()[0] || 'G').toUpperCase();
          return `
            <div class="list-row pr-switch-row" data-pid="${esc(p.id)}" style="cursor:pointer;padding:8px 10px;" title="Cliquer pour basculer sur ce profil Google">
              <div style="width:30px;height:30px;border-radius:50%;background:${esc(p.color || '#34a853')};color:#fff;font-weight:700;font-size:12px;display:flex;align-items:center;justify-content:center;overflow:hidden;flex-shrink:0;">
                ${p.avatar_url ? `<img src="${esc(p.avatar_url)}" referrerpolicy="no-referrer" style="width:100%;height:100%;object-fit:cover;" onerror="this.parentElement.textContent='${esc(pi)}'" />` : pi}
              </div>
              <div class="list-main">
                <div class="list-title">${esc(p.name)}</div>
                <div class="list-sub">${esc(p.email || 'Profil Google isolé')}</div>
              </div>
              <div class="list-actions">
                <button class="icon-btn pr-open-win" data-pid="${esc(p.id)}" title="Ouvrir dans une 2e fenêtre" style="width:24px;height:24px;">${ic('detach', 'ic ic-sm')}</button>
                ${p.id !== 'default' ? `<button class="icon-btn pr-del-prof" data-pid="${esc(p.id)}" title="Supprimer ce profil" style="width:24px;height:24px;">${ic('trash', 'ic ic-sm')}</button>` : ''}
              </div>
            </div>
          `;
        }).join('') : `<div style="font-size:12px;color:var(--text-secondary);padding:6px 4px 10px;">Ajoute un 2e profil pour connecter plusieurs comptes Google séparés (Perso, Travail, Gaming...).</div>`}

        <button class="btn btn-primary btn-sm" id="pr-add-profile" style="width:100%;margin:4px 0 10px;">
          ${ic('plus', 'ic ic-sm')} Ajouter un autre profil Google
        </button>

        <div class="menu-divider"></div>
        <button class="menu-item" id="pr-pass"><span class="menu-item-left">${ic('key')}<span>Mots de passe et saisie automatique</span></span></button>
        <button class="menu-item" id="pr-google"><span class="menu-item-left">${ic('google')}<span>Gérer votre compte Google</span></span></button>
        <button class="menu-item" id="pr-photo"><span class="menu-item-left">${ic('upload')}<span>Changer la photo de profil</span></span></button>
        <button class="menu-item" id="pr-settings"><span class="menu-item-left">${ic('settings')}<span>Paramètres Ferrum</span></span></button>
        <div class="menu-divider"></div>
        <button class="menu-item" id="pr-incog"><span class="menu-item-left">${ic('incognito')}<span>Fenêtre Privée (Mode Minuit)</span></span></button>
        <button class="menu-item" id="pr-newwin"><span class="menu-item-left">${ic('newWindow')}<span>Nouvelle fenêtre</span></span></button>
      `;
      box.querySelector('#prof-avatar-click').onclick = () => ipc('pick_profile_avatar');
      const sg = box.querySelector('#prof-signin-google');
      if (sg) sg.onclick = () => { ipc('new_tab', { url: 'https://accounts.google.com/ServiceLogin?continue=https://www.google.com' }); closeSidePanel(); };
      box.querySelector('#pr-photo').onclick = () => ipc('pick_profile_avatar');
      box.querySelector('#prof-edit-btn').onclick = () => openProfileModal();
      box.querySelector('#pr-add-profile').onclick = () => openAddProfileModal();
      box.querySelectorAll('.pr-switch-row').forEach(row => {
        row.onclick = (e) => {
          if (e.target.closest('.pr-open-win') || e.target.closest('.pr-del-prof')) return;
          ipc('switch_profile', { id: row.dataset.pid, close_current: true });
        };
      });
      box.querySelectorAll('.pr-open-win').forEach(btn => {
        btn.onclick = (e) => {
          e.stopPropagation();
          ipc('switch_profile', { id: btn.dataset.pid, close_current: false });
          closeSidePanel();
        };
      });
      box.querySelectorAll('.pr-del-prof').forEach(btn => {
        btn.onclick = (e) => {
          e.stopPropagation();
          ipc('delete_profile', { id: btn.dataset.pid });
        };
      });
      box.querySelector('#pr-pass').onclick = () => { ipc('new_tab', { url: 'ferrum://passwords' }); closeSidePanel(); };
      box.querySelector('#pr-google').onclick = () => { ipc('new_tab', { url: 'https://myaccount.google.com' }); closeSidePanel(); };
      box.querySelector('#pr-settings').onclick = () => { ipc('new_tab', { url: 'ferrum://settings' }); closeSidePanel(); };
      box.querySelector('#pr-incog').onclick = () => { ipc('new_window', { incognito: true }); closeSidePanel(); };
      box.querySelector('#pr-newwin').onclick = () => { ipc('new_window', {}); closeSidePanel(); };
    }
    else if (activeSidePanel === 'ext_card') {
      const ext = state.extensions.find(e => e.id === activeExtCardId);
      if (!ext) { activeSidePanel = 'extensions'; ipc('close_extension_popup_panel'); renderSidePanel(); return; }
      const hasNativePopup = !ext.builtin && !!(ext.popup_rel || ext.popup_path);
      const isFerrumShield = ext.id === 'ferrum-adblock';
      const isFerrumTranslate = ext.id === 'ferrum-translate';
      const trLangs = [
        ['fr', 'Français'], ['en', 'English'], ['es', 'Español'], ['de', 'Deutsch'],
        ['it', 'Italiano'], ['pt', 'Português'], ['ar', 'العربية'], ['tr', 'Türkçe'],
        ['ru', 'Русский'], ['ja', '日本語'], ['zh-CN', '中文']
      ];
      box.innerHTML = `
        <div class="ext-card-panel">
          <div class="card" style="padding:11px 12px;margin-bottom:8px;flex-shrink:0;">
            <div style="display:flex;align-items:center;gap:10px;margin-bottom:8px;">
              <div class="ext-icon" style="width:32px;height:32px;">
                ${ext.icon_data_url ? `<img src="${esc(ext.icon_data_url)}" style="width:20px;height:20px;border-radius:4px;" />` : ic(ext.icon || 'puzzle', 'ic ic-sm')}
              </div>
              <div style="flex:1;min-width:0;">
                <div style="font-size:13.5px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${esc(ext.name)}</div>
                <div style="font-size:11px;color:var(--text-secondary);">v${esc(ext.version)} • ${ext.runtime_id ? 'Native Chromium' : 'Extension Ferrum'}</div>
              </div>
              <label class="switch" title="Activer / Désactiver"><input type="checkbox" id="ec-toggle" ${ext.enabled ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div style="display:flex;gap:5px;">
              <button class="btn btn-sm" id="ec-pin" style="flex:1;">${ic('pin', 'ic ic-sm')} ${ext.pinned ? 'Désépingler' : 'Épingler'}</button>
              ${hasNativePopup ? `<button class="btn btn-sm" id="ec-tab" title="Ouvrir en plein onglet">${ic('detach', 'ic ic-sm')}</button>` : ''}
              <button class="btn btn-sm" id="ec-manage" title="Gérer">${ic('settings', 'ic ic-sm')}</button>
              ${!ext.builtin ? `<button class="btn btn-danger btn-sm" id="ec-rm" title="Supprimer">${ic('trash', 'ic ic-sm')}</button>` : ''}
            </div>
          </div>
          ${hasNativePopup ? `
            <div id="ext-popup-slot" class="ext-popup-slot">
              <span>Chargement de l'extension...</span>
            </div>
          ` : isFerrumTranslate ? `
            <div class="card" style="padding:14px;">
              <div style="font-size:12.5px;font-weight:600;margin-bottom:10px;display:flex;align-items:center;gap:7px;">
                ${ic('translate', 'ic ic-sm')} Traduire cette page instantanément
              </div>
              <div style="display:flex;gap:6px;margin-bottom:12px;">
                <button class="btn btn-primary" id="ec-tr-fr" style="flex:1;">${ic('translate', 'ic ic-sm')} Traduire en Français</button>
                <button class="btn" id="ec-tr-orig" title="Restaurer la langue d'origine">Original</button>
              </div>
              <div style="font-size:11px;color:var(--text-secondary);font-weight:600;margin-bottom:7px;">OU CHOISIR UNE AUTRE LANGUE</div>
              <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">
                ${trLangs.map(([code, name]) => `<button class="btn btn-sm ec-tr-lang" data-lang="${code}">${name}</button>`).join('')}
              </div>
              <div style="font-size:11px;color:var(--text-secondary);margin-top:12px;line-height:1.45;">
                Compatible avec tous les sites (YouTube, Reddit, GitHub, Chrome Web Store, articles) • Traduction complète sans recharger la page.
              </div>
            </div>
          ` : isFerrumShield ? `
            <div class="card" style="text-align:center;padding:18px;">
              <div style="font-size:11px;color:var(--text-secondary);text-transform:uppercase;">Ferrum Shield — Bloqués au total</div>
              <div style="font-size:28px;font-weight:700;margin-top:4px;color:var(--accent);">${state.config.total_ads_blocked || 0}</div>
              <div style="font-size:12px;color:var(--text-secondary);margin-top:2px;">${state.ads_blocked_tab || 0} sur cette page</div>
            </div>
          ` : `
            <div class="card" style="font-size:12.5px;color:var(--text-secondary);line-height:1.5;">
              ${esc(ext.description)}
            </div>
          `}
        </div>
      `;
      box.querySelector('#ec-toggle').onclick = () => ipc('toggle_extension', { id: ext.id });
      box.querySelector('#ec-pin').onclick = () => ipc('toggle_extension_pin', { id: ext.id });
      const tBtn = box.querySelector('#ec-tab');
      if (tBtn) tBtn.onclick = () => { ipc('open_extension_popup', { id: ext.id }); closeSidePanel(); };
      box.querySelector('#ec-manage').onclick = () => { ipc('new_tab', { url: 'ferrum://extensions' }); closeSidePanel(); };
      const rBtn = box.querySelector('#ec-rm');
      if (rBtn) rBtn.onclick = () => { ipc('remove_extension', { id: ext.id }); closeSidePanel(); };
      if (isFerrumTranslate) {
        box.querySelector('#ec-tr-fr').onclick = () => { ipc('translate_page', { lang: uiLang() }); closeSidePanel(); };
        box.querySelector('#ec-tr-orig').onclick = () => { ipc('restore_translation'); closeSidePanel(); };
        box.querySelectorAll('.ec-tr-lang').forEach(b => {
          b.onclick = () => { ipc('translate_page', { lang: b.dataset.lang }); closeSidePanel(); };
        });
      }
      if (hasNativePopup) measureAndSyncExtPopup(null);
    }
    else if (activeSidePanel === 'extensions') {
      const adblockConflicts = (state.extensions || []).filter(e => e.enabled && (e.id === 'ferrum-adblock' || /ublock|youblock|adblock|adguard|ghostery/i.test(e.name || '')));
      box.innerHTML = `
        ${adblockConflicts.length >= 2 ? `
          <div style="background:rgba(245,158,11,0.13);border:1px solid rgba(245,158,11,0.45);border-radius:10px;padding:10px 11px;margin-bottom:10px;font-size:12px;line-height:1.45;">
            <div style="font-weight:700;color:#b45309;margin-bottom:4px;">⚠️ ${adblockConflicts.length} bloqueurs actifs en même temps</div>
            <div style="color:var(--text-secondary);margin-bottom:8px;">Empiler plusieurs bloqueurs provoque l'erreur YouTube <em>« Contenu indisponible »</em>.</div>
            <button class="btn btn-primary btn-sm" id="sp-fix-yt-conflict" style="width:100%;">⚡ Corriger les conflits YouTube</button>
          </div>
        ` : ''}
        <div style="font-size:12px;color:var(--text-secondary);margin-bottom:10px;">
          Clique sur l'épingle pour afficher ou masquer une extension dans la barre du haut.
        </div>
        ${state.extensions.map(ext => `
          <div class="list-row">
            <div class="ext-icon" style="width:30px;height:30px;">${ext.icon_data_url ? `<img src="${esc(ext.icon_data_url)}" style="width:19px;height:19px;border-radius:4px;" />` : ic(ext.icon || 'puzzle', 'ic ic-sm')}</div>
            <div class="list-main">
              <div class="list-title">${esc(ext.name)}</div>
              <div class="list-sub">${ext.enabled ? 'Activée' : 'Désactivée'}</div>
            </div>
            <button class="pin-icon-btn sp-ext-pin ${ext.pinned ? 'pinned' : ''}" data-id="${esc(ext.id)}" title="${ext.pinned ? 'Désépingler de la barre' : 'Épingler dans la barre'}">
              ${ic('pin', 'ic ic-sm')}
            </button>
            <label class="switch">
              <input type="checkbox" class="sp-ext-toggle" data-id="${esc(ext.id)}" ${ext.enabled ? 'checked' : ''} />
              <span class="slider"></span>
            </label>
          </div>
        `).join('')}
        <div class="menu-divider"></div>
        <button class="menu-item" id="sp-repair-yt"><span class="menu-item-left">${ic('play')}<span>Réparer la lecture YouTube</span></span></button>
        <button class="menu-item" id="sp-open-ext"><span class="menu-item-left">${ic('settings')}<span>Gérer les extensions</span></span></button>
        <button class="menu-item" id="sp-import-chrome"><span class="menu-item-left">${ic('google')}<span>Importer depuis Google Chrome</span></span></button>
        <button class="menu-item" id="sp-load-ext"><span class="menu-item-left">${ic('folder')}<span>Charger un dossier local</span></span></button>
      `;
      const spFixBtn = box.querySelector('#sp-fix-yt-conflict');
      if (spFixBtn) spFixBtn.onclick = () => { ipc('repair_youtube_playback'); closeSidePanel(); };
      box.querySelector('#sp-repair-yt').onclick = () => { ipc('repair_youtube_playback'); closeSidePanel(); };
      box.querySelector('#sp-open-ext').onclick = () => { ipc('new_tab', { url: 'ferrum://extensions' }); closeSidePanel(); };
      box.querySelector('#sp-load-ext').onclick = () => ipc('install_extension_folder');
      box.querySelector('#sp-import-chrome').onclick = () => ipc('import_chrome_extensions');
      box.querySelectorAll('.sp-ext-pin').forEach(b => b.onclick = () => ipc('toggle_extension_pin', { id: b.dataset.id }));
      box.querySelectorAll('.sp-ext-toggle').forEach(inp => inp.onchange = () => ipc('toggle_extension', { id: inp.dataset.id }));
    }
    else if (activeSidePanel === 'downloads') {
      const activeCnt = state.downloads.filter(d => d.status === 'downloading').length;
      box.innerHTML = `
        <div style="display:flex;gap:6px;margin-bottom:10px;">
          <button class="btn btn-primary btn-sm" id="sp-open-dl" style="flex:1;">Tout afficher</button>
          <button class="btn btn-sm" id="sp-dl-folder" title="Ouvrir le dossier Téléchargements">${ic('folder', 'ic ic-sm')}</button>
          <button class="btn btn-sm" id="sp-clear-dl" title="Effacer les téléchargements terminés">Effacer</button>
        </div>
        ${activeCnt > 0 ? `<div style="font-size:11px;font-weight:600;color:var(--accent);margin-bottom:7px;letter-spacing:0.3px;">EN COURS (${activeCnt})</div>` : ''}
        <div id="sp-dl-items"></div>
      `;
      box.querySelector('#sp-open-dl').onclick = () => { ipc('new_tab', { url: 'ferrum://downloads' }); closeSidePanel(); };
      box.querySelector('#sp-dl-folder').onclick = () => ipc('open_download_dir');
      box.querySelector('#sp-clear-dl').onclick = () => ipc('clear_finished_downloads');
      renderSideDownloadsList();
    }
    else if (activeSidePanel === 'bm_overflow') {
      const hiddenList = overflowBookmarks.length ? overflowBookmarks : state.bookmarks;
      box.innerHTML = `
        <div style="font-size:11.5px;color:var(--text-secondary);margin-bottom:8px;">
          Astuce : glisse n'importe quel favori vers la barre du haut pour l'épingler où tu veux.
        </div>
        <div style="display:flex;gap:6px;margin-bottom:10px;">
          <input class="input-field" id="sp-ov-search" placeholder="Filtrer (${hiddenList.length} favoris)..." style="height:30px;" />
          <button class="btn btn-sm" id="sp-ov-all">Gérer</button>
        </div>
        <div id="sp-ov-list"></div>
      `;
      box.querySelector('#sp-ov-all').onclick = () => { ipc('new_tab', { url: 'ferrum://bookmarks' }); closeSidePanel(); };
      const drawOv = (q = '') => {
        const ql = q.toLowerCase();
        const items = hiddenList.filter(b => !ql || b.title.toLowerCase().includes(ql) || b.url.toLowerCase().includes(ql));
        const listEl = box.querySelector('#sp-ov-list');
        listEl.innerHTML = items.map(b => {
          const favImg = faviconImgHtml(b.url, b.title, 15, 'width:15px;height:15px;');
          return `
            <div class="list-row bm-folder-row" data-bm-id="${esc(b.id)}" data-title="${esc(b.title)}" data-url="${esc(b.url)}" title="Glisser vers la barre de favoris ou cliquer pour ouvrir">
              <div class="ext-icon" style="width:26px;height:26px;">${favImg || ic('star', 'ic ic-sm')}</div>
              <div class="list-main">
                <div class="list-title">${esc(b.title)}</div>
                <div class="list-sub">${esc(domainOf(b.url) || b.url)}</div>
              </div>
              <div class="list-actions">
                <button class="icon-btn ov-bm-edit" data-id="${esc(b.id)}" title="Renommer / Modifier" style="width:24px;height:24px;">${ic('edit', 'ic ic-sm')}</button>
                <button class="icon-btn ov-bm-del" data-id="${esc(b.id)}" title="Supprimer" style="width:24px;height:24px;">${ic('close', 'ic ic-sm')}</button>
              </div>
            </div>
          `;
        }).join('') || '<div style="color:var(--text-secondary);text-align:center;padding:20px;font-size:12px;">Aucun favori trouvé.</div>';
        listEl.querySelectorAll('.bm-folder-row').forEach(r => {
          r.addEventListener('pointerdown', (e) => {
            if (e.button !== 0 || e.target.closest('.ov-bm-del') || e.target.closest('.ov-bm-edit')) return;
            dragFolderBmState = {
              bmId: r.dataset.bmId,
              title: r.dataset.title || '',
              url: r.dataset.url || '',
              rowEl: r,
              pointerId: e.pointerId,
              startX: e.clientX,
              startY: e.clientY,
              moved: false,
              targetBarIndex: -1,
              targetFolderId: null,
              targetFolderAfter: false
            };
          });
          r.onclick = (e) => {
            if (window.__ferrumJustDraggedBm) {
              window.__ferrumJustDraggedBm = false;
              return;
            }
            if (!e.target.closest('.ov-bm-del') && !e.target.closest('.ov-bm-edit')) {
              ipc('navigate', { input: r.dataset.url });
              closeSidePanel();
            }
          };
        });
        listEl.querySelectorAll('.ov-bm-edit').forEach(b => b.onclick = (e) => {
          e.stopPropagation();
          const bm = state.bookmarks.find(x => x.id === b.dataset.id);
          if (bm) openBookmarkModal(bm);
        });
        listEl.querySelectorAll('.ov-bm-del').forEach(b => b.onclick = (e) => {
          e.stopPropagation();
          ipc('delete_bookmark', { id: b.dataset.id });
        });
      };
      drawOv();
      box.querySelector('#sp-ov-search').oninput = (e) => drawOv(e.target.value);
    }
    else if (activeSidePanel === 'bookmarks') {
      box.innerHTML = `
        <div style="display:flex;gap:6px;margin-bottom:8px;">
          <button class="btn btn-primary btn-sm" id="sp-bm-cur" style="flex:1;">${ic('plus', 'ic ic-sm')} Nouveau favori</button>
          <button class="btn btn-sm" id="sp-open-bm">Gérer</button>
        </div>
        <div style="font-size:11.5px;color:var(--text-secondary);margin-bottom:8px;">
          Glisse un favori vers la barre du haut pour le placer où tu veux.
        </div>
        ${state.bookmarks.map(b => {
          const favImg = faviconImgHtml(b.url, b.title, 15, 'width:15px;height:15px;');
          return `
          <div class="list-row bm-folder-row" data-bm-id="${esc(b.id)}" data-title="${esc(b.title)}" data-url="${esc(b.url)}" title="Glisser vers la barre de favoris ou cliquer pour ouvrir">
            <div class="ext-icon" style="width:26px;height:26px;">${favImg || ic('star', 'ic ic-sm')}</div>
            <div class="list-main">
              <div class="list-title">${esc(b.title)}</div>
              <div class="list-sub">${esc(domainOf(b.url) || b.url)}</div>
            </div>
            <div class="list-actions">
              <button class="icon-btn sp-bm-edit" data-id="${esc(b.id)}" title="Renommer / Modifier" style="width:26px;height:26px;">${ic('edit', 'ic ic-sm')}</button>
              <button class="icon-btn sp-bm-del" data-id="${esc(b.id)}" title="Supprimer" style="width:26px;height:26px;">${ic('close', 'ic ic-sm')}</button>
            </div>
          </div>`;
        }).join('')}
      `;
      box.querySelector('#sp-bm-cur').onclick = () => openBookmarkModal(null);
      box.querySelector('#sp-open-bm').onclick = () => { ipc('new_tab', { url: 'ferrum://bookmarks' }); closeSidePanel(); };
      box.querySelectorAll('.bm-folder-row').forEach(r => {
        r.addEventListener('pointerdown', (e) => {
          if (e.button !== 0 || e.target.closest('.sp-bm-del') || e.target.closest('.sp-bm-edit')) return;
          dragFolderBmState = {
            bmId: r.dataset.bmId,
            title: r.dataset.title || '',
            url: r.dataset.url || '',
            rowEl: r,
            pointerId: e.pointerId,
            startX: e.clientX,
            startY: e.clientY,
            moved: false,
            targetBarIndex: -1,
            targetFolderId: null,
            targetFolderAfter: false
          };
        });
        r.onclick = (e) => {
          if (window.__ferrumJustDraggedBm) {
            window.__ferrumJustDraggedBm = false;
            return;
          }
          if (!e.target.closest('.sp-bm-del') && !e.target.closest('.sp-bm-edit')) {
            ipc('navigate', { input: r.dataset.url });
            closeSidePanel();
          }
        };
      });
      box.querySelectorAll('.sp-bm-edit').forEach(b => b.onclick = (e) => {
        e.stopPropagation();
        const bm = state.bookmarks.find(x => x.id === b.dataset.id);
        if (bm) openBookmarkModal(bm);
      });
      box.querySelectorAll('.sp-bm-del').forEach(b => b.onclick = (e) => {
        e.stopPropagation();
        ipc('delete_bookmark', { id: b.dataset.id });
      });
    }
    else if (activeSidePanel === 'notes') {
      box.innerHTML = `
        <div style="font-size:12px;color:var(--text-secondary);margin-bottom:8px;">Notes quotidiennes sauvegardées automatiquement.</div>
        <textarea id="sp-notes-area" class="input-field" style="height:calc(100% - 84px);padding:11px;resize:none;line-height:1.55;">${esc(state.quick_notes || '')}</textarea>
        <div style="display:flex;gap:6px;margin-top:9px;">
          <button class="btn btn-sm" id="sp-notes-copy">${ic('copy', 'ic ic-sm')} Copier</button>
          <button class="btn btn-sm" id="sp-notes-time">${ic('history', 'ic ic-sm')} + Heure</button>
        </div>
      `;
      const ta = box.querySelector('#sp-notes-area');
      ta.oninput = () => {
        state.quick_notes = ta.value;
        clearTimeout(notesSaveTimer);
        notesSaveTimer = setTimeout(() => ipc('save_notes', { text: ta.value }), 350);
      };
      box.querySelector('#sp-notes-copy').onclick = () => copyText(ta.value, 'Notes copiées');
      box.querySelector('#sp-notes-time').onclick = () => {
        ta.value += '\n[' + new Date().toLocaleString('fr-FR') + '] ';
        ta.dispatchEvent(new Event('input'));
        ta.focus();
      };
    }
  }

  // =========================================================================
  // INTERNAL PAGES (`ferrum://...`) — SMART DIFFING TO AVOID DOM THRASH
  // =========================================================================
  function renderViewport(force = false) {
    const tab = activeTab();
    const vp = document.getElementById('internal-viewport');
    const ph = document.getElementById('web-placeholder');

    if (!tab || !tab.url.startsWith('ferrum://')) {
      vp.classList.add('hidden');
      ph.classList.remove('hidden');
      lastViewportKey = '';
      return;
    }

    ph.classList.add('hidden');
    vp.classList.remove('hidden');

    const route = tab.url.split('?')[0].toLowerCase();
    const key = [
      route, tab.id, tab.is_incognito, state.config.theme, settingsTab, welcomeStep,
      state.shortcuts.map(s => s.id + s.title + s.url).join(','),
      state.credentials.map(c => c.id + c.username + c.domain).join(','),
      state.vault_locked, state.vault_has_master,
      state.bookmarks.map(b => b.id + b.title + b.url + b.on_bar).join(','),
      state.history.length,
      state.downloads.map(d => d.id + d.status + d.total_bytes).join(','),
      dlFilter,
      state.extensions.map(e => e.id + e.enabled).join(','),
      (state.detected_browsers || []).map(b => b.id + b.bookmarks_count + b.extensions_count).join(','),
      lastImportSummary ? (lastImportSummary.browser_name + lastImportSummary.bookmarks_added + lastImportSummary.history_added + lastImportSummary.extensions_added) : '',
      state.config.total_ads_blocked, state.config.show_bookmarks_bar,
      state.config.adblock_enabled, state.config.block_popups,
      state.config.memory_saver_minutes, state.config.gaming_eco_mode, state.config.default_zoom,
      state.config.download_dir, state.config.startup_url,
      state.config.google_safe_search, state.config.google_suggestions,
      state.config.google_language, state.config.ui_language, state.resolved_ui_language,
      state.config.fast_startup_boost, state.config.auto_check_updates, state.config.startup_mode,
      state.config.offer_save_passwords, state.config.auto_fill_passwords,
      state.config.profile_name, state.active_profile_id, (state.profiles || []).length,
      state.update ? (state.update.status + ':' + (state.update.available ? state.update.available.version : '') + ':' + state.update.error) : ''
    ].join('|');

    if (!force && key === lastViewportKey) return;
    lastViewportKey = key;

    if (route === 'ferrum://newtab') renderNewTabPage(vp, tab);
    else if (route === 'ferrum://welcome') renderWelcomePage(vp);
    else if (route === 'ferrum://passwords') renderPasswordsPage(vp);
    else if (route === 'ferrum://extensions') renderExtensionsPage(vp);
    else if (route === 'ferrum://settings') renderSettingsPage(vp);
    else if (route === 'ferrum://history') renderHistoryPage(vp);
    else if (route === 'ferrum://bookmarks') renderBookmarksPage(vp);
    else if (route === 'ferrum://downloads') renderDownloadsPage(vp);
    else if (route === 'ferrum://about') renderAboutPage(vp);
    else renderNewTabPage(vp, tab);
  }

  function renderNewTabPage(vp, tab) {
    const now = new Date();
    const hr = now.getHours();
    const lang = uiLang();
    const loc = (LANG_META[lang] && LANG_META[lang].locale) || 'en-US';
    const greeting = hr < 5 ? t('greetNight') : hr < 12 ? t('greetMorning') : hr < 18 ? t('greetAfternoon') : t('greetEvening');
    const timeStr = now.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' });
    const dateStr = now.toLocaleDateString(loc, { weekday: 'long', day: 'numeric', month: 'long' });
    const enabledExts = state.extensions.filter(e => e.enabled).length;

    vp.innerHTML = `
      <div class="ntp-page">
        <div class="ntp-top-bar">
          <div class="ntp-clock">
            <strong>${esc(timeStr)}</strong>
            <span>${esc(greeting)} • ${esc(dateStr)}</span>
          </div>
          <div class="ntp-quick-links">
            <button class="ntp-link-btn" data-nav="https://mail.google.com">Gmail</button>
            <button class="ntp-link-btn" data-nav="https://images.google.com">Images</button>
            <button class="ntp-link-btn" data-nav="ferrum://passwords">${ic('key', 'ic ic-sm')} ${esc(t('passwords'))}</button>
            <button class="ntp-link-btn" data-nav="ferrum://extensions">${ic('puzzle', 'ic ic-sm')} ${esc(t('extensions'))}</button>
            <button class="ntp-link-btn" data-nav="ferrum://settings">${ic('settings', 'ic ic-sm')} ${esc(t('settings'))}</button>
          </div>
        </div>

        <div class="ntp-hero">
          ${tab.is_incognito ? `
            <div class="card" style="width:100%;border-color:var(--incognito-accent);margin-bottom:22px;">
              <div style="font-size:15px;font-weight:600;display:flex;align-items:center;gap:8px;margin-bottom:4px;">${ic('incognito')} ${esc(t('privateTitle'))}</div>
              <div style="color:var(--text-secondary);font-size:12.5px;">${esc(t('privateDesc'))}</div>
            </div>
          ` : ''}

          <div class="google-wordmark">
            <div class="google-wordmark-text">
              <span class="g-b">G</span><span class="g-r">o</span><span class="g-y">o</span><span class="g-b">g</span><span class="g-g">l</span><span class="g-r">e</span>
            </div>
          </div>

          <form class="ntp-search-box" id="ntp-google-form">
            ${ic('search')}
            <input id="ntp-search-input" type="text" placeholder="${esc(t('omniPlaceholder'))}" autofocus />
            <button type="submit" class="btn btn-primary btn-sm btn-pill">${esc(t('searchBtn'))}</button>
          </form>

          <div class="shortcuts-grid">
            ${state.shortcuts.map(s => {
              const favImg = faviconImgHtml(s.url, s.title, 24);
              return `
                <div class="shortcut-tile" data-url="${esc(s.url)}">
                  <button class="shortcut-edit" data-edit="${esc(s.id)}" title="Renommer / Modifier">${ic('edit', 'ic ic-sm')}</button>
                  <button class="shortcut-del" data-del="${esc(s.id)}" title="Supprimer">${ic('close', 'ic ic-sm')}</button>
                  <div class="shortcut-icon">
                    ${favImg || ic('globe')}
                  </div>
                  <span class="shortcut-label">${esc(s.title)}</span>
                </div>
              `;
            }).join('')}
            <div class="shortcut-tile" id="ntp-add-shortcut">
              <div class="shortcut-icon">${ic('plus', 'ic ic-lg')}</div>
              <span class="shortcut-label">Ajouter</span>
            </div>
          </div>
        </div>

        <div class="ntp-footer">
          <div class="ntp-mini-stats">
            <span class="ntp-stat-pill" data-nav="ferrum://settings">${ic('shield', 'ic ic-sm')} <strong>${state.config.total_ads_blocked || 0}</strong> bloqués</span>
            <span class="ntp-stat-pill" data-nav="ferrum://passwords">${ic('key', 'ic ic-sm')} <strong>${state.credentials.length}</strong> mots de passe</span>
            <span class="ntp-stat-pill" data-nav="ferrum://extensions">${ic('puzzle', 'ic ic-sm')} <strong>${enabledExts}</strong> extensions</span>
          </div>
          ${!tab.is_incognito ? `
            <div class="ntp-theme-dock">
              ${[['light', 'Clair'], ['dark', 'Sombre'], ['midnight', 'Minuit'], ['ocean', 'Océan']].map(([th, lbl]) => `
                <button class="btn btn-sm btn-pill ${state.config.theme === th ? 'btn-primary' : ''}" data-theme="${th}">${lbl}</button>
              `).join('')}
            </div>
          ` : `<span class="pill-tag" style="background:rgba(197,138,249,0.16);color:var(--incognito-accent);">${ic('incognito', 'ic ic-sm')} Mode Privé Minuit</span>`}
        </div>
      </div>
    `;

    vp.querySelector('#ntp-google-form').onsubmit = (e) => {
      e.preventDefault();
      const val = vp.querySelector('#ntp-search-input').value.trim();
      if (val) ipc('navigate', { input: val });
    };
    vp.querySelectorAll('[data-nav]').forEach(el => el.onclick = () => ipc('navigate', { input: el.dataset.nav }));
    vp.querySelectorAll('.shortcut-tile[data-url]').forEach(el => {
      el.onclick = (e) => {
        if (!e.target.closest('.shortcut-del') && !e.target.closest('.shortcut-edit')) {
          ipc('navigate', { input: el.dataset.url });
        }
      };
    });
    vp.querySelectorAll('.shortcut-edit').forEach(btn => btn.onclick = (e) => {
      e.stopPropagation();
      const sc = state.shortcuts.find(x => x.id === btn.dataset.edit);
      if (sc) openShortcutModal(sc);
    });
    vp.querySelectorAll('.shortcut-del').forEach(btn => btn.onclick = (e) => {
      e.stopPropagation();
      ipc('delete_shortcut', { id: btn.dataset.del });
    });
    vp.querySelector('#ntp-add-shortcut').onclick = () => openShortcutModal(null);
    vp.querySelectorAll('[data-theme]').forEach(btn => btn.onclick = () => ipc('update_config', { patch: { theme: btn.dataset.theme } }));

    // Auto-focus Google search Omnibox immediately on New Tab so user can type with ZERO click!
    const modalOpenNow = !document.getElementById('modal-backdrop').classList.contains('hidden');
    if (!modalOpenNow && !activeSidePanel) {
      requestAnimationFrame(() => {
        const o = document.getElementById('omnibox-input');
        if (o && document.activeElement !== vp.querySelector('#ntp-search-input')) {
          o.focus();
          o.select();
        }
      });
    }
  }

  function renderPasswordsPage(vp) {
    if (state.vault_locked) {
      vp.innerHTML = `
        <div class="page-shell" style="max-width:520px;padding-top:54px;">
          <div class="card" style="text-align:center;padding:34px 28px;">
            <div style="width:58px;height:58px;margin:0 auto 14px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;">
              ${ic('lock', 'ic ic-lg')}
            </div>
            <h1 style="justify-content:center;font-size:20px;margin-bottom:8px;">Coffre-fort verrouillé</h1>
            <div style="color:var(--text-secondary);font-size:13px;line-height:1.55;margin-bottom:20px;">
              <strong>Protection Anti-Piratage active :</strong> aucune clé n'est enregistrée sur le disque (PBKDF2-SHA256 250 000 tours + AES-256-GCM). Même en cas de piratage du PC, personne ne peut lire tes mots de passe sans ton mot de passe maître.
            </div>
            <input class="input-field" id="pw-unlock-input" type="password" placeholder="Entre ton mot de passe maître..." style="margin-bottom:12px;height:38px;text-align:center;" />
            <button class="btn btn-primary" id="pw-unlock-submit" style="width:100%;height:38px;">${ic('key', 'ic ic-sm')} Déverrouiller le coffre</button>
          </div>
        </div>
      `;
      const inp = vp.querySelector('#pw-unlock-input');
      const runUnlock = () => { if (inp.value) ipc('vault_unlock', { passphrase: inp.value }); };
      vp.querySelector('#pw-unlock-submit').onclick = runUnlock;
      inp.onkeydown = (e) => { if (e.key === 'Enter') runUnlock(); };
      setTimeout(() => inp.focus(), 30);
      return;
    }

    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <div>
            <h1>${ic('key', 'ic ic-lg')} Mots de passe et saisie automatique</h1>
            <div style="margin-top:6px;display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
              <span class="pill-tag pill-green">${ic('lock', 'ic ic-sm')} ${state.vault_has_master ? 'Anti-Piratage PBKDF2-250k + AES-256' : 'AES-256-GCM + Windows DPAPI'}</span>
              <span class="pill-tag pill-blue">${state.credentials.length} compte(s)</span>
            </div>
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button class="btn btn-primary" id="pw-add">${ic('plus', 'ic ic-sm')} Ajouter</button>
            <button class="btn" id="pw-import">${ic('download', 'ic ic-sm')} Importer CSV</button>
            <button class="btn" id="pw-export">${ic('upload', 'ic ic-sm')} Exporter CSV</button>
          </div>
        </div>

        <div class="card" style="border-color:${state.vault_has_master ? 'var(--success)' : 'var(--accent)'};">
          <div class="card-title" style="justify-content:space-between;">
            <span style="display:inline-flex;align-items:center;gap:8px;">${ic('shield', 'ic ic-sm')} Protection Anti-Piratage (Anti-Infostealer)</span>
            <span class="pill-tag ${state.vault_has_master ? 'pill-green' : 'pill-blue'}">${state.vault_has_master ? 'PROTECTION MAXIMALE' : 'WINDOWS DPAPI'}</span>
          </div>
          ${state.vault_has_master ? `
            <div style="font-size:12.5px;color:var(--text-secondary);line-height:1.5;margin-bottom:12px;">
              Ton coffre est protégé par <strong>Mot de passe Maître</strong> : la clé locale a été <strong>supprimée du disque</strong>. Un pirate ou malware sur ton PC ne peut <strong>jamais</strong> déchiffrer tes mots de passe.
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;">
              <button class="btn btn-primary btn-sm" id="pw-lock-now">${ic('lock', 'ic ic-sm')} Verrouiller maintenant</button>
              <button class="btn btn-danger btn-sm" id="pw-rm-master">Désactiver le mot de passe maître</button>
            </div>
          ` : `
            <div style="font-size:12.5px;color:var(--text-secondary);line-height:1.5;margin-bottom:12px;">
              Tes mots de passe sont chiffrés en AES-256-GCM + Windows DPAPI. Pour empêcher <strong>même un pirate connecté à ta session Windows</strong> de récupérer tes mots de passe, active un <strong>Mot de passe Maître</strong> (supprime toute clé du disque !).
            </div>
            <button class="btn btn-primary btn-sm" id="pw-enable-master">${ic('lock', 'ic ic-sm')} Activer le Mot de passe Maître (Anti-Piratage)</button>
          `}
        </div>

        <div class="card">
          <div class="card-title">${ic('bolt', 'ic ic-sm')} Connexion rapide & Générateur</div>
          <div class="setting-row">
            <div>
              <strong>Proposer d'enregistrer les mots de passe</strong>
              <div class="setting-desc">Capture automatiquement tes connexions sur tous les sites (y compris Google, Discord, GitHub) et propose la sauvegarde en 1 clic.</div>
            </div>
            <label class="switch"><input type="checkbox" id="pw-opt-offer" ${state.config.offer_save_passwords ? 'checked' : ''} /><span class="slider"></span></label>
          </div>
          <div class="setting-row">
            <div>
              <strong>Remplissage automatique instantané</strong>
              <div class="setting-desc">Remplit tes identifiants dès l'ouverture d'une page de connexion connue.</div>
            </div>
            <label class="switch"><input type="checkbox" id="pw-opt-auto" ${state.config.auto_fill_passwords ? 'checked' : ''} /><span class="slider"></span></label>
          </div>
          <div style="display:flex;gap:8px;align-items:center;margin-top:12px;">
            <input class="input-field" id="pw-gen-display" readonly value="${esc(lastGeneratedPw)}" placeholder="Génère un mot de passe fort aléatoire..." style="font-family:monospace;" />
            <button class="btn btn-primary" id="pw-gen-run">Générer</button>
            <button class="btn" id="pw-gen-cp">${ic('copy', 'ic ic-sm')} Copier</button>
          </div>
        </div>

        <input class="input-field" id="pw-search" placeholder="Rechercher un site ou un identifiant..." style="margin-bottom:14px;" />
        <div id="pw-list"></div>

        ${state.never_save.length ? `
          <div class="card" style="margin-top:20px;">
            <div class="card-title">Sites jamais enregistrés</div>
            ${state.never_save.map(d => `
              <div class="setting-row"><span>${esc(d)}</span><button class="btn btn-sm pw-rm-never" data-domain="${esc(d)}">Retirer</button></div>
            `).join('')}
          </div>
        ` : ''}
      </div>
    `;

    vp.querySelector('#pw-add').onclick = () => openCredentialModal(null, '');
    vp.querySelector('#pw-import').onclick = () => ipc('import_passwords_csv');
    vp.querySelector('#pw-export').onclick = () => ipc('export_passwords_csv');
    const enMaster = vp.querySelector('#pw-enable-master');
    if (enMaster) enMaster.onclick = () => openMasterPasswordModal();
    const lockNow = vp.querySelector('#pw-lock-now');
    if (lockNow) lockNow.onclick = () => ipc('vault_lock');
    const rmMaster = vp.querySelector('#pw-rm-master');
    if (rmMaster) rmMaster.onclick = () => ipc('vault_remove_master');
    vp.querySelector('#pw-opt-offer').onchange = (e) => ipc('update_config', { patch: { offer_save_passwords: e.target.checked } });
    vp.querySelector('#pw-opt-auto').onchange = (e) => ipc('update_config', { patch: { auto_fill_passwords: e.target.checked } });
    vp.querySelector('#pw-gen-run').onclick = () => ipc('generate_password', { length: 20, symbols: true, numbers: true });
    vp.querySelector('#pw-gen-cp').onclick = () => {
      const val = vp.querySelector('#pw-gen-display').value;
      if (val) copyText(val, 'Mot de passe copié');
    };
    vp.querySelectorAll('.pw-rm-never').forEach(b => b.onclick = () => ipc('remove_never_save', { domain: b.dataset.domain }));

    const drawList = (q = '') => {
      const listEl = vp.querySelector('#pw-list');
      const ql = q.toLowerCase();
      const items = state.credentials.filter(c => !ql || c.domain.toLowerCase().includes(ql) || c.username.toLowerCase().includes(ql));
      if (!items.length) {
        listEl.innerHTML = `<div class="card" style="text-align:center;color:var(--text-secondary);padding:32px;">Aucun identifiant enregistré.</div>`;
        return;
      }
      listEl.innerHTML = items.map(c => {
        const rev = revealedCredIds.has(c.id);
        const favImg = faviconImgHtml(c.url || ('https://' + c.domain), c.domain, 18, 'width:18px;height:18px;');
        return `
          <div class="list-row">
            <div style="display:flex;align-items:center;gap:12px;flex:1;min-width:0;">
              <div class="ext-icon" style="width:34px;height:34px;">
                ${favImg || ic('key', 'ic ic-sm')}
              </div>
              <div class="list-main">
                <div class="list-title">${esc(c.domain)} <span class="pill-tag" style="margin-left:6px;">${c.use_count || 1}x</span></div>
                <div class="list-sub">${esc(c.username)} • <span class="selectable" style="font-family:monospace;">${rev ? esc(c.password) : '••••••••••••'}</span></div>
              </div>
            </div>
            <div class="list-actions">
              <button class="btn btn-sm pw-open" data-url="${esc(c.url || ('https://' + c.domain))}" title="Ouvrir">${ic('detach', 'ic ic-sm')}</button>
              <button class="btn btn-sm pw-eye" data-id="${esc(c.id)}" title="Afficher/Masquer">${ic(rev ? 'eyeOff' : 'eye', 'ic ic-sm')}</button>
              <button class="btn btn-sm pw-cp" data-val="${esc(c.password)}" title="Copier">${ic('copy', 'ic ic-sm')}</button>
              <button class="btn btn-sm pw-edit" data-id="${esc(c.id)}" title="Modifier">${ic('edit', 'ic ic-sm')}</button>
              <button class="btn btn-danger btn-sm pw-del" data-id="${esc(c.id)}" title="Supprimer">${ic('trash', 'ic ic-sm')}</button>
            </div>
          </div>
        `;
      }).join('');
      listEl.querySelectorAll('.pw-open').forEach(b => b.onclick = () => ipc('new_tab', { url: b.dataset.url }));
      listEl.querySelectorAll('.pw-eye').forEach(b => b.onclick = () => {
        if (revealedCredIds.has(b.dataset.id)) revealedCredIds.delete(b.dataset.id);
        else revealedCredIds.add(b.dataset.id);
        drawList(vp.querySelector('#pw-search').value);
      });
      listEl.querySelectorAll('.pw-cp').forEach(b => b.onclick = () => copyText(b.dataset.val, 'Mot de passe copié'));
      listEl.querySelectorAll('.pw-edit').forEach(b => b.onclick = () => {
        const cred = state.credentials.find(x => x.id === b.dataset.id);
        if (cred) openCredentialModal(cred, cred.url);
      });
      listEl.querySelectorAll('.pw-del').forEach(b => b.onclick = () => ipc('delete_credential', { id: b.dataset.id }));
    };
    drawList();
    vp.querySelector('#pw-search').oninput = (e) => drawList(e.target.value);
  }

  function renderExtensionsPage(vp) {
    const adblockConflicts = (state.extensions || []).filter(e => e.enabled && (e.id === 'ferrum-adblock' || /ublock|youblock|adblock|adguard|ghostery/i.test(e.name || '')));
    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <div>
            <h1>${ic('puzzle', 'ic ic-lg')} Extensions Chrome &amp; Ferrum</h1>
            <div style="margin-top:4px;color:var(--text-secondary);">Les extensions activées apparaissent directement en haut dans ta barre d'outils pour les activer/désactiver en 1 clic.</div>
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button class="btn btn-primary" id="ext-open-store">${ic('globe', 'ic ic-sm')} Ouvrir le Chrome Web Store</button>
            <button class="btn" id="ext-repair-yt">${ic('play', 'ic ic-sm')} Réparer YouTube</button>
            <button class="btn" id="ext-import-chrome">${ic('google', 'ic ic-sm')} Importer Chrome</button>
            <button class="btn" id="ext-install">${ic('folder', 'ic ic-sm')} Dossier local</button>
            <button class="btn" id="ext-reload">${ic('reload', 'ic ic-sm')}</button>
          </div>
        </div>

        ${adblockConflicts.length >= 2 ? `
          <div class="card" style="border:1px solid rgba(245,158,11,0.5);background:rgba(245,158,11,0.09);display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;">
            <div style="flex:1;min-width:240px;">
              <div style="font-weight:700;font-size:14px;color:#b45309;margin-bottom:4px;">⚠️ Conflit détecté : ${adblockConflicts.length} bloqueurs de pub activés en même temps</div>
              <div style="font-size:12.5px;color:var(--text-secondary);line-height:1.45;">
                Actifs : <strong>${adblockConflicts.map(e => esc(e.name)).join(' + ')}</strong>. Utiliser plusieurs bloqueurs simultanément déclenche l'erreur YouTube <em>« Contenu indisponible, réessayez plus tard »</em>. Garde un seul bloqueur moderne.
              </div>
            </div>
            <button class="btn btn-primary" id="ext-fix-yt-conflicts">⚡ Corriger en 1 clic &amp; recharger YouTube</button>
          </div>
        ` : ''}

        <div class="card">
          <div class="card-title">${ic('download', 'ic ic-sm')} Télécharger directement une extension du Chrome Web Store</div>
          <div style="display:flex;gap:8px;align-items:center;">
            <input class="input-field" id="ext-cws-url" placeholder="Colle l'URL Chrome Web Store (ex: https://chromewebstore.google.com/detail/dark-reader/eimadpbcbfnmbkopoojfekhnkhdbieeh)..." />
            <button class="btn btn-primary" id="ext-cws-go">Télécharger &amp; Installer</button>
          </div>
          <div style="font-size:11.5px;color:var(--text-secondary);margin-top:7px;">
            Astuce : quand tu navigues sur le <strong>Chrome Web Store</strong> dans Ferrum, un bouton bleu <em>+ Ajouter à Ferrum</em> apparaît automatiquement en bas à droite !
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:10px;">
            <button class="btn btn-sm" id="ext-quick-gtranslate">${ic('translate', 'ic ic-sm')} + Google Traduction (Officiel Chrome)</button>
            <button class="btn btn-sm" id="ext-quick-immersive">${ic('translate', 'ic ic-sm')} + Immersive Translate (Chrome)</button>
          </div>
        </div>

        <div class="ext-grid">
          ${state.extensions.map(ext => `
            <div class="ext-card">
              <div class="ext-card-top">
                <div class="ext-icon">${ext.icon_data_url ? `<img src="${esc(ext.icon_data_url)}" style="width:26px;height:26px;border-radius:6px;" />` : ic(ext.icon || 'puzzle', 'ic ic-md')}</div>
                <div style="flex:1;min-width:0;">
                  <div style="display:flex;align-items:center;gap:8px;">
                    <strong style="font-size:14.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${esc(ext.name)}</strong>
                    <span class="pill-tag">v${esc(ext.version)}</span>
                  </div>
                  <div style="font-size:12px;color:var(--text-secondary);margin-top:4px;line-height:1.45;">${esc(ext.description)}</div>
                </div>
              </div>
              <div class="ext-card-footer">
                <span style="font-size:12px;color:${ext.enabled ? 'var(--success)' : 'var(--text-secondary)'};font-weight:600;">
                  ${ext.enabled ? 'Activée (visible en haut)' : 'Désactivée'}
                </span>
                <div style="display:flex;align-items:center;gap:8px;">
                  ${ext.popup_path && ext.enabled ? `<button class="btn btn-sm ext-pop" data-id="${esc(ext.id)}">Ouvrir</button>` : ''}
                  ${!ext.builtin ? `<button class="btn btn-danger btn-sm ext-rm" data-id="${esc(ext.id)}">Supprimer</button>` : ''}
                  <label class="switch"><input type="checkbox" class="ext-sw" data-id="${esc(ext.id)}" ${ext.enabled ? 'checked' : ''} /><span class="slider"></span></label>
                </div>
              </div>
            </div>
          `).join('')}
        </div>
      </div>
    `;
    vp.querySelector('#ext-open-store').onclick = () => ipc('new_tab', { url: 'https://chromewebstore.google.com' });
    vp.querySelector('#ext-repair-yt').onclick = () => ipc('repair_youtube_playback');
    const fixYtBtn = vp.querySelector('#ext-fix-yt-conflicts');
    if (fixYtBtn) fixYtBtn.onclick = () => ipc('repair_youtube_playback');
    vp.querySelector('#ext-import-chrome').onclick = () => ipc('import_chrome_extensions');
    vp.querySelector('#ext-install').onclick = () => ipc('install_extension_folder');
    vp.querySelector('#ext-reload').onclick = () => ipc('reload_extensions');
    vp.querySelector('#ext-cws-go').onclick = () => {
      const val = vp.querySelector('#ext-cws-url').value.trim();
      if (val) ipc('download_chrome_extension', { url: val });
    };
    vp.querySelector('#ext-quick-gtranslate').onclick = () => ipc('download_chrome_extension', { url: 'aapbdbdomjkkjkaonfhkkikfgjllcleb' });
    vp.querySelector('#ext-quick-immersive').onclick = () => ipc('download_chrome_extension', { url: 'bpoadfkcbjbfhfodiogcnhhhpibjhbnh' });
    vp.querySelectorAll('.ext-pop').forEach(btn => btn.onclick = () => ipc('open_extension_popup', { id: btn.dataset.id }));
    vp.querySelectorAll('.ext-sw').forEach(sw => sw.onchange = () => ipc('toggle_extension', { id: sw.dataset.id }));
    vp.querySelectorAll('.ext-rm').forEach(btn => btn.onclick = () => ipc('remove_extension', { id: btn.dataset.id }));
  }

  function getFerrumLogoSrc() {
    const el = document.getElementById('ferrum-brand-logo');
    return el ? el.src : '';
  }

  function renderWelcomePage(vp) {
    const browsers = state.detected_browsers || [];
    const cfg = state.config;
    vp.innerHTML = `
      <div class="welcome-shell">
        <div class="welcome-card">
          <div class="welcome-steps-bar">
            <span class="w-dot ${welcomeStep === 0 ? 'active' : welcomeStep > 0 ? 'done' : ''}">1. Points forts</span>
            <span class="w-sep"></span>
            <span class="w-dot ${welcomeStep === 1 ? 'active' : welcomeStep > 1 ? 'done' : ''}">2. Importer vos données</span>
            <span class="w-sep"></span>
            <span class="w-dot ${welcomeStep === 2 ? 'active' : ''}">3. Personnaliser</span>
          </div>

          ${welcomeStep === 0 ? `
            <div style="text-align:center;margin-bottom:24px;">
              <img src="${esc(getFerrumLogoSrc())}" width="66" height="66" alt="Ferrum" style="border-radius:50%;margin-bottom:10px;display:inline-block;" />
              <h1 style="font-size:26px;justify-content:center;margin-bottom:6px;">Bienvenue sur Ferrum</h1>
              <div style="color:var(--text-secondary);font-size:14px;">Le navigateur premium propulsé par <strong>Rust</strong> — développé par <strong>Sil-FK</strong>.</div>
              <div style="margin-top:12px;display:inline-flex;align-items:center;gap:8px;">
                <span style="font-size:12px;color:var(--text-secondary);">${ic('translate', 'ic ic-sm')} ${esc(t('langTitle'))} :</span>
                <select class="input-field" id="w-uilang" style="width:220px;height:30px;font-size:12px;">
                  <option value="auto" ${(!cfg.ui_language || cfg.ui_language === 'auto') ? 'selected' : ''}>${esc(t('langAuto'))} : ${esc((LANG_META[state.detected_os_language || 'fr'] || LANG_META.en).name)})</option>
                  ${Object.entries(LANG_META).map(([code, m]) => `<option value="${code}" ${cfg.ui_language === code ? 'selected' : ''}>${esc(m.name)} (${code})</option>`).join('')}
                </select>
              </div>
            </div>

            <div class="feature-grid">
              <div class="feature-tile">
                <div class="feature-ic">${ic('bolt', 'ic ic-md')}</div>
                <strong>Moteur Rust ultra-léger (~25 Mo)</strong>
                <p>Ouverture instantanée, 0 % CPU au repos et mise en veille automatique des onglets inactifs pour économiser ta RAM.</p>
              </div>
              <div class="feature-tile">
                <div class="feature-ic">${ic('google', 'ic ic-md')}</div>
                <strong>Recherche 100 % Google</strong>
                <p>Barre intelligente avec suggestions Google en temps réel et saisie directe dès l'ouverture d'un nouvel onglet.</p>
              </div>
              <div class="feature-tile">
                <div class="feature-ic">${ic('shield', 'ic ic-md')}</div>
                <strong>Coffre Anti-Piratage AES-256</strong>
                <p>Chiffrement Windows DPAPI + option Mot de passe Maître PBKDF2-250k (0 clé sur le disque contre les pirates et malwares).</p>
              </div>
              <div class="feature-tile">
                <div class="feature-ic">${ic('puzzle', 'ic ic-md')}</div>
                <strong>Extensions Chrome &amp; Traducteur</strong>
                <p>Compatible Chrome Web Store, bloqueur de pubs natif, traduction complète instantanée et inspecteur intégré.</p>
              </div>
            </div>

            <div class="welcome-actions">
              <button class="btn" id="w-skip">Passer</button>
              <button class="btn btn-primary" id="w-next-1">Importer mes données &rarr;</button>
            </div>
          ` : ''}

          ${welcomeStep === 1 ? `
            <div style="margin-bottom:18px;">
              <h2 style="font-size:20px;margin-bottom:6px;display:flex;align-items:center;gap:9px;">${ic('download', 'ic ic-md')} Importer depuis un autre navigateur</h2>
              <div style="color:var(--text-secondary);font-size:13px;">Récupère instantanément tes favoris, ton historique et tes extensions en 1 clic.</div>
            </div>

            ${lastImportSummary ? `
              <div class="card" style="border-color:var(--success);background:var(--success-soft);padding:12px 14px;margin-bottom:14px;">
                <strong style="color:var(--success);">${ic('check', 'ic ic-sm')} Import réussi depuis ${esc(lastImportSummary.browser_name)} !</strong>
                <div style="font-size:12.5px;margin-top:4px;">${lastImportSummary.bookmarks_added} favori(s) • ${lastImportSummary.history_added} page(s) d'historique • ${lastImportSummary.extensions_added} extension(s)</div>
              </div>
            ` : ''}

            ${browsers.length ? `
              <div style="display:flex;flex-direction:column;gap:8px;margin-bottom:14px;">
                ${browsers.map(b => `
                  <div class="list-row" style="padding:12px 14px;">
                    <div class="list-main">
                      <div class="list-title" style="font-size:14px;">${esc(b.name)}</div>
                      <div class="list-sub">${b.bookmarks_count} favori(s) • ${b.has_history ? 'Historique disponible' : 'Pas d\'historique'} • ${b.extensions_count} extension(s)</div>
                    </div>
                    <button class="btn btn-primary btn-sm w-imp-btn" data-bid="${esc(b.id)}">${ic('download', 'ic ic-sm')} Importer tout</button>
                  </div>
                `).join('')}
              </div>
            ` : `
              <div class="card" style="text-align:center;color:var(--text-secondary);padding:20px;">
                Aucun autre navigateur Chromium détecté automatiquement.
              </div>
            `}

            <div class="card" style="display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 14px;">
              <div>
                <strong>Mots de passe (Chrome / Edge / Brave / Firefox)</strong>
                <div class="setting-desc">Importe ton fichier CSV de mots de passe et chiffre-les immédiatement en AES-256.</div>
              </div>
              <button class="btn btn-sm" id="w-imp-csv">${ic('key', 'ic ic-sm')} Importer CSV</button>
            </div>

            <div class="welcome-actions">
              <button class="btn" id="w-back-0">&larr; Retour</button>
              <button class="btn btn-primary" id="w-next-2">Personnaliser Ferrum &rarr;</button>
            </div>
          ` : ''}

          ${welcomeStep === 2 ? `
            <div style="margin-bottom:18px;">
              <h2 style="font-size:20px;margin-bottom:6px;display:flex;align-items:center;gap:9px;">${ic('settings', 'ic ic-md')} Personnalise ton expérience</h2>
              <div style="color:var(--text-secondary);font-size:13px;">Choisis ton thème préféré et configure ton profil en 5 secondes.</div>
            </div>

            <div class="card">
              <div class="setting-row">
                <div><strong>Thème visuel</strong><div class="setting-desc">Change l'apparence instantanément.</div></div>
                <div style="display:flex;gap:6px;">
                  ${[['light', 'Clair'], ['dark', 'Sombre'], ['midnight', 'Minuit'], ['ocean', 'Océan']].map(([th, l]) => `
                    <button class="btn btn-sm ${cfg.theme === th ? 'btn-primary' : ''}" data-wtheme="${th}">${l}</button>
                  `).join('')}
                </div>
              </div>
              <div class="setting-row">
                <div><strong>Ton prénom / profil</strong><div class="setting-desc">Affiché en haut à droite du navigateur.</div></div>
                <input class="input-field" id="w-prof-name" value="${esc(cfg.profile_name || 'Mon Profil')}" style="width:190px;" />
              </div>
              <div class="setting-row">
                <div><strong>Bouclier Anti-Pub &amp; Trackers</strong><div class="setting-desc">Bloque automatiquement les pubs et traqueurs dès le premier site.</div></div>
                <label class="switch"><input type="checkbox" id="w-adblock" ${cfg.adblock_enabled ? 'checked' : ''} /><span class="slider"></span></label>
              </div>
              <div class="setting-row">
                <div><strong>Définir comme navigateur par défaut</strong><div class="setting-desc">Ouvre tes liens Windows directement dans Ferrum.</div></div>
                <button class="btn btn-sm" id="w-default-app">${ic('monitor', 'ic ic-sm')} Ouvrir Windows</button>
              </div>
            </div>

            <div class="welcome-actions">
              <button class="btn" id="w-back-1">&larr; Retour</button>
              <button class="btn btn-primary" id="w-finish">${ic('check', 'ic ic-sm')} Commencer à naviguer</button>
            </div>
          ` : ''}
        </div>
      </div>
    `;

    const skip = vp.querySelector('#w-skip');
    if (skip) skip.onclick = () => ipc('complete_onboarding');
    const wLang = vp.querySelector('#w-uilang');
    if (wLang) wLang.onchange = () => ipc('update_config', { patch: { ui_language: wLang.value } });
    const n1 = vp.querySelector('#w-next-1');
    if (n1) n1.onclick = () => { welcomeStep = 1; renderViewport(true); };
    const b0 = vp.querySelector('#w-back-0');
    if (b0) b0.onclick = () => { welcomeStep = 0; renderViewport(true); };
    const n2 = vp.querySelector('#w-next-2');
    if (n2) n2.onclick = () => { welcomeStep = 2; renderViewport(true); };
    const b1 = vp.querySelector('#w-back-1');
    if (b1) b1.onclick = () => { welcomeStep = 1; renderViewport(true); };
    vp.querySelectorAll('.w-imp-btn').forEach(btn => {
      btn.onclick = () => ipc('import_browser_data', { browser_id: btn.dataset.bid, bookmarks: true, history: true, extensions: true });
    });
    const csvBtn = vp.querySelector('#w-imp-csv');
    if (csvBtn) csvBtn.onclick = () => ipc('import_passwords_csv');
    vp.querySelectorAll('[data-wtheme]').forEach(btn => btn.onclick = () => ipc('update_config', { patch: { theme: btn.dataset.wtheme } }));
    const adEl = vp.querySelector('#w-adblock');
    if (adEl) adEl.onchange = () => ipc('update_config', { patch: { adblock_enabled: adEl.checked } });
    const defEl = vp.querySelector('#w-default-app');
    if (defEl) defEl.onclick = () => ipc('open_default_apps');
    const fin = vp.querySelector('#w-finish');
    if (fin) fin.onclick = () => {
      const pn = vp.querySelector('#w-prof-name');
      if (pn && pn.value.trim()) ipc('update_config', { patch: { profile_name: pn.value.trim() } });
      ipc('complete_onboarding');
    };
  }

  function renderSettingsPage(vp) {
    const cfg = state.config;
    const browsers = state.detected_browsers || [];
    const curVer = (state.update && state.update.current_version) || '2.2.2';
    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <h1>${ic('settings', 'ic ic-lg')} ${esc(t('settings'))}</h1>
          <span class="pill-tag pill-blue">Ferrum v${esc(curVer)} • par Sil-FK</span>
        </div>

        <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:18px;">
          ${[
            ['appearance', t('stAppearance')],
            ['google', t('stGoogle')],
            ['import', t('stImport')],
            ['performance', t('stPerf')],
            ['privacy', t('stPrivacy')],
            ['startup', t('stStartup')],
            ['shortcuts', t('stShortcuts')]
          ].map(([id, lbl]) => `<button class="btn btn-sm btn-pill ${settingsTab === id ? 'btn-primary' : ''}" data-stab="${id}">${esc(lbl)}</button>`).join('')}
        </div>

        ${settingsTab === 'appearance' ? `
          <div class="card">
            <div class="card-title">${esc(t('themeSection'))}</div>
            <div class="setting-row">
              <div><strong>${esc(t('langTitle'))}</strong><div class="setting-desc">${esc(t('langDesc'))}</div></div>
              <select class="input-field" id="cfg-uilang" style="width:235px;">
                <option value="auto" ${(!cfg.ui_language || cfg.ui_language === 'auto') ? 'selected' : ''}>${esc(t('langAuto'))} : ${esc((LANG_META[state.detected_os_language || 'fr'] || LANG_META.en).name)})</option>
                ${Object.entries(LANG_META).map(([code, m]) => `<option value="${code}" ${cfg.ui_language === code ? 'selected' : ''}>${esc(m.name)} (${code})</option>`).join('')}
              </select>
            </div>
            <div class="setting-row">
              <div><strong>${esc(t('themeLabel'))}</strong><div class="setting-desc">Bascule instantanément entre Clair Chrome, Sombre, Minuit ou Océan.</div></div>
              <div style="display:flex;gap:6px;">
                ${[['light', t('themeLight')], ['dark', t('themeDark')], ['midnight', t('themeMidnight')], ['ocean', t('themeOcean')]].map(([th, l]) => `
                  <button class="btn btn-sm ${cfg.theme === th ? 'btn-primary' : ''}" data-set-theme="${th}">${esc(l)}</button>
                `).join('')}
              </div>
            </div>
            <div class="setting-row">
              <div><strong>Afficher la barre de favoris</strong><div class="setting-desc">Affiche tes sites épinglés sous la barre d'adresse (Ctrl+Maj+B). Glisse-les pour les réorganiser.</div></div>
              <label class="switch"><input type="checkbox" id="cfg-bmbar" ${cfg.show_bookmarks_bar ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Zoom par défaut</strong><div class="setting-desc">Zoom appliqué à l'onglet actif et aux nouveaux onglets.</div></div>
              <select class="input-field" id="cfg-zoom" style="width:120px;">
                ${[0.8, 0.9, 1.0, 1.1, 1.25, 1.5].map(z => `<option value="${z}" ${Math.abs((cfg.default_zoom || 1) - z) < 0.02 ? 'selected' : ''}>${Math.round(z * 100)}%</option>`).join('')}
              </select>
            </div>
            <div class="setting-row">
              <div><strong>Guide de bienvenue Ferrum</strong><div class="setting-desc">Revoir la présentation des points forts et l'assistant de configuration.</div></div>
              <button class="btn btn-sm" id="cfg-open-welcome">${ic('bolt', 'ic ic-sm')} Ouvrir l'assistant</button>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'import' ? `
          <div class="card">
            <div class="card-title" style="justify-content:space-between;">
              <span style="display:inline-flex;align-items:center;gap:8px;">${ic('download', 'ic ic-sm')} Importer depuis un autre navigateur (Chrome, Edge, Brave, Opera, Vivaldi)</span>
              <button class="btn btn-sm" id="imp-rescan">${ic('reload', 'ic ic-sm')} Détecter</button>
            </div>

            ${lastImportSummary ? `
              <div class="card" style="border-color:var(--success);background:var(--success-soft);padding:12px 14px;margin-bottom:14px;">
                <strong style="color:var(--success);">${ic('check', 'ic ic-sm')} Import terminé depuis ${esc(lastImportSummary.browser_name)}</strong>
                <div style="font-size:12.5px;margin-top:4px;">
                  ${lastImportSummary.bookmarks_added} favori(s) ajouté(s) • ${lastImportSummary.history_added} page(s) d'historique • ${lastImportSummary.extensions_added} extension(s) chargée(s)
                </div>
              </div>
            ` : ''}

            ${browsers.length ? `
              <div style="display:flex;gap:14px;flex-wrap:wrap;margin-bottom:14px;padding:10px 12px;background:var(--bg-surface-2);border-radius:10px;font-size:12.5px;">
                <label style="display:inline-flex;align-items:center;gap:6px;cursor:pointer;"><input type="checkbox" id="imp-opt-bm" checked /> Favoris &amp; Barre de favoris</label>
                <label style="display:inline-flex;align-items:center;gap:6px;cursor:pointer;"><input type="checkbox" id="imp-opt-hist" checked /> Historique récent</label>
                <label style="display:inline-flex;align-items:center;gap:6px;cursor:pointer;"><input type="checkbox" id="imp-opt-ext" checked /> Extensions Chrome</label>
              </div>
              ${browsers.map(b => `
                <div class="list-row" style="padding:12px 14px;">
                  <div class="list-main">
                    <div class="list-title" style="font-size:14px;">${esc(b.name)}</div>
                    <div class="list-sub">${b.bookmarks_count} favori(s) • ${b.has_history ? 'Historique présent' : 'Pas d\'historique'} • ${b.extensions_count} extension(s)</div>
                  </div>
                  <button class="btn btn-primary btn-sm cfg-imp-go" data-bid="${esc(b.id)}">${ic('download', 'ic ic-sm')} Importer maintenant</button>
                </div>
              `).join('')}
            ` : `
              <div style="color:var(--text-secondary);padding:18px 4px;font-size:13px;">
                Aucun navigateur Chromium détecté sur ce PC. Cliquez sur « Détecter » ou importez vos mots de passe via CSV ci-dessous.
              </div>
            `}
          </div>

          <div class="card">
            <div class="card-title">${ic('key', 'ic ic-sm')} Importer ou Exporter tes Mots de passe</div>
            <div class="setting-row">
              <div>
                <strong>Importer des favoris depuis un fichier HTML</strong>
                <div class="setting-desc">Compatible Firefox, DuckDuckGo, Safari, Chrome, Edge (fichier bookmarks.html).</div>
              </div>
              <button class="btn btn-sm" id="imp-bm-html">${ic('bookmark', 'ic ic-sm')} Importer HTML</button>
            </div>
            <div class="setting-row">
              <div>
                <strong>Importer les mots de passe depuis un fichier CSV</strong>
                <div class="setting-desc">Compatible Chrome, Edge, Brave, Firefox, Bitwarden. Chiffrés immédiatement en AES-256-GCM.</div>
              </div>
              <button class="btn btn-primary btn-sm" id="imp-csv-btn">${ic('download', 'ic ic-sm')} Importer CSV</button>
            </div>
            <div class="setting-row">
              <div>
                <strong>Exporter tes mots de passe Ferrum (CSV)</strong>
                <div class="setting-desc">Sauvegarde portable vers un autre gestionnaire si besoin.</div>
              </div>
              <button class="btn btn-sm" id="exp-csv-btn">${ic('upload', 'ic ic-sm')} Exporter CSV</button>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'google' ? `
          <div class="card">
            <div class="card-title">${ic('google', 'ic ic-sm')} Moteur de recherche : Google (Exclusif)</div>
            <div class="setting-row">
              <div><strong>Moteur verrouillé sur Google</strong><div class="setting-desc">Toutes les recherches utilisent exclusivement google.com.</div></div>
              <span class="pill-tag pill-green">${ic('check', 'ic ic-sm')} Actif</span>
            </div>
            <div class="setting-row">
              <div><strong>Suggestions Google en temps réel</strong><div class="setting-desc">Affiche l'autocomplétion Google pendant la saisie.</div></div>
              <label class="switch"><input type="checkbox" id="cfg-gsug" ${cfg.google_suggestions ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Google SafeSearch</strong><div class="setting-desc">Filtre les résultats explicites.</div></div>
              <label class="switch"><input type="checkbox" id="cfg-gsafe" ${cfg.google_safe_search ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Langue Google</strong><div class="setting-desc">Langue des résultats et suggestions.</div></div>
              <select class="input-field" id="cfg-glang" style="width:165px;">
                ${Object.entries(LANG_META).map(([code, m]) => `<option value="${code}" ${cfg.google_language === code ? 'selected' : ''}>${esc(m.name)} (${code})</option>`).join('')}
              </select>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'performance' ? `
          <div class="card">
            <div class="card-title">${ic('bolt', 'ic ic-sm')} Économiseur de RAM, CPU &amp; Mode Jeu</div>
            <div class="setting-row">
              <div>
                <strong>Démarrage instantané (~25 ms, mode veille ultra-léger)</strong>
                <div class="setting-desc">À la fermeture, libère tous tes onglets et garde Ferrum en veille à 0 % CPU / 0 % GPU pour qu'il s'affiche instantanément au clic suivant (sans chargement visible).</div>
              </div>
              <label class="switch"><input type="checkbox" id="cfg-fast-boot" ${cfg.fast_startup_boost !== false ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div>
                <strong>Mode Jeu automatique (0 % CPU / GPU en arrière-plan)</strong>
                <div class="setting-desc">Quand tu lances un jeu (Alt+Tab ou fenêtre réduite), Ferrum passe automatiquement en priorité basse Windows, libère la RAM/GPU des pages et met les onglets inactifs en veille pour ne jamais faire baisser tes FPS.</div>
              </div>
              <label class="switch"><input type="checkbox" id="cfg-gaming" ${cfg.gaming_eco_mode !== false ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Mise en veille automatique des onglets inactifs</strong><div class="setting-desc">Libère automatiquement la RAM et le CPU des onglets en arrière-plan (0% CPU au repos).</div></div>
              <select class="input-field" id="cfg-mem" style="width:185px;">
                <option value="0" ${cfg.memory_saver_minutes === 0 ? 'selected' : ''}>Désactivé</option>
                <option value="1" ${cfg.memory_saver_minutes === 1 ? 'selected' : ''}>Ultra-Éco (1 min)</option>
                <option value="2" ${cfg.memory_saver_minutes === 2 ? 'selected' : ''}>Équilibré (2 min)</option>
                <option value="5" ${cfg.memory_saver_minutes === 5 ? 'selected' : ''}>Après 5 minutes</option>
                <option value="15" ${cfg.memory_saver_minutes === 15 ? 'selected' : ''}>Après 15 minutes</option>
              </select>
            </div>
            <div class="setting-row">
              <div><strong>Optimiser maintenant</strong><div class="setting-desc">Met en veille tous les onglets d'arrière-plan non épinglés et compresse la mémoire immédiatement.</div></div>
              <button class="btn btn-primary btn-sm" id="cfg-sleep-now">Libérer la RAM</button>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'privacy' ? `
          <div class="card">
            <div class="card-title">${ic('shield', 'ic ic-sm')} Sécurité & Confidentialité</div>
            <div class="setting-row">
              <div><strong>Bloqueur de pubs & trackers intégré</strong><div class="setting-desc">Filtrage O(1) en Rust (${cfg.total_ads_blocked || 0} éléments bloqués).</div></div>
              <label class="switch"><input type="checkbox" id="cfg-adblock" ${cfg.adblock_enabled ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Bloquer les fenêtres pop-up</strong><div class="setting-desc">Empêche les ouvertures d'onglets publicitaires automatiques.</div></div>
              <label class="switch"><input type="checkbox" id="cfg-popups" ${cfg.block_popups ? 'checked' : ''} /><span class="slider"></span></label>
            </div>
            <div class="setting-row">
              <div><strong>Protection Anti-Piratage des mots de passe</strong><div class="setting-desc">${state.vault_has_master ? 'Mot de passe Maître actif (PBKDF2 250k + AES-256, 0 clé sur disque).' : 'Chiffrement Windows DPAPI actif — activez un Mot de passe Maître pour une protection totale.'}</div></div>
              <button class="btn btn-sm" id="cfg-open-vault">${ic('lock', 'ic ic-sm')} Gérer le coffre</button>
            </div>
            <div class="setting-row">
              <div><strong>Supprimer les données de navigation</strong><div class="setting-desc">Efface l'historique, le cache, les cookies et la liste des téléchargements.</div></div>
              <button class="btn btn-danger btn-sm" id="cfg-clear-data">Effacer tout</button>
            </div>
            <div class="setting-row">
              <div><strong>Réinitialiser les paramètres par défaut</strong><div class="setting-desc">Remet les réglages d'origine sans toucher à tes favoris ni mots de passe.</div></div>
              <button class="btn btn-sm" id="cfg-reset-all">Réinitialiser</button>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'startup' ? `
          <div class="card">
            <div class="card-title">Démarrage & Téléchargements</div>
            <div class="setting-row">
              <div><strong>Au démarrage</strong><div class="setting-desc">Comportement à l'ouverture de Ferrum.</div></div>
              <select class="input-field" id="cfg-startup" style="width:230px;">
                <option value="newtab" ${cfg.startup_mode === 'newtab' ? 'selected' : ''}>Page Nouvel Onglet Google</option>
                <option value="restore" ${cfg.startup_mode === 'restore' ? 'selected' : ''}>Reprendre les onglets précédents</option>
                <option value="custom" ${cfg.startup_mode === 'custom' ? 'selected' : ''}>Ouvrir une page personnalisée</option>
              </select>
            </div>
            ${cfg.startup_mode === 'custom' ? `
              <div class="setting-row">
                <div style="flex:1;"><strong>URL de démarrage personnalisée</strong><div class="setting-desc">Adresse ouverte automatiquement au lancement.</div></div>
                <div style="display:flex;gap:6px;width:300px;">
                  <input class="input-field" id="cfg-startup-url" value="${esc(cfg.startup_url || 'https://www.google.com')}" placeholder="https://www.google.com" />
                  <button class="btn btn-primary btn-sm" id="cfg-startup-url-save">OK</button>
                </div>
              </div>
            ` : ''}
            <div class="setting-row">
              <div><strong>Dossier de téléchargement</strong><div class="setting-desc selectable">${esc(cfg.download_dir)}</div></div>
              <div style="display:flex;gap:6px;">
                <button class="btn btn-sm" id="cfg-dl-open">${ic('detach', 'ic ic-sm')} Ouvrir</button>
                <button class="btn btn-sm" id="cfg-dl-dir">${ic('folder', 'ic ic-sm')} Modifier</button>
              </div>
            </div>
            <div class="setting-row">
              <div><strong>Navigateur par défaut Windows</strong><div class="setting-desc">Définir Ferrum pour ouvrir tous vos liens web.</div></div>
              <button class="btn btn-primary btn-sm" id="cfg-default-win">${ic('monitor', 'ic ic-sm')} Applications par défaut</button>
            </div>
            <div class="setting-row">
              <div>
                <strong>Mises à jour automatiques (GitHub)</strong>
                <div class="setting-desc">Vérifie automatiquement les nouvelles versions sur <code>github.com/Sil-FK/ferrum</code> en arrière-plan (0 ms au démarrage) et propose la mise à jour en 1 clic.</div>
              </div>
              <div style="display:flex;align-items:center;gap:10px;">
                <button class="btn btn-sm" id="cfg-check-upd">${ic('reload', 'ic ic-sm')} Vérifier</button>
                <label class="switch"><input type="checkbox" id="cfg-auto-upd" ${cfg.auto_check_updates !== false ? 'checked' : ''} /><span class="slider"></span></label>
              </div>
            </div>
          </div>
        ` : ''}

        ${settingsTab === 'shortcuts' ? `
          <div class="card">
            <div class="card-title">Raccourcis clavier</div>
            ${[
              ['Ctrl + T', 'Nouvel onglet (écriture directe)'],
              ['Ctrl + N', 'Nouvelle fenêtre indépendante'],
              ['Ctrl + Maj + N', 'Nouvelle fenêtre privée'],
              ['Alt + D / Glisser bas', 'Détacher l\'onglet dans une nouvelle fenêtre'],
              ['Ctrl + W / Ctrl + Maj + T', 'Fermer / Rouvrir le dernier onglet'],
              ['Ctrl + L', 'Barre de recherche Google'],
              ['Alt + T', 'Traduire toute la page en français (instantané)'],
              ['Ctrl + F', 'Rechercher dans la page'],
              ['F11', 'Mode Plein écran'],
              ['Alt + P', 'Mots de passe & Connexion rapide'],
              ['Ctrl + Maj + Suppr', 'Effacer les données de navigation'],
              ['Ctrl + Maj + Q', 'Quitter Ferrum instantanément'],
              ['F12', 'Inspecteur intégré sur la page']
            ].map(([k, d]) => `<div class="setting-row"><span>${esc(d)}</span><span class="pill-tag pill-blue" style="font-family:monospace;">${esc(k)}</span></div>`).join('')}
          </div>
        ` : ''}
      </div>
    `;

    vp.querySelectorAll('[data-stab]').forEach(b => b.onclick = () => { settingsTab = b.dataset.stab; renderViewport(true); });
    vp.querySelectorAll('[data-set-theme]').forEach(b => b.onclick = () => ipc('update_config', { patch: { theme: b.dataset.setTheme } }));
    const bindChk = (sel, key) => { const el = vp.querySelector(sel); if (el) el.onchange = () => ipc('update_config', { patch: { [key]: el.checked } }); };
    bindChk('#cfg-bmbar', 'show_bookmarks_bar');
    bindChk('#cfg-gsug', 'google_suggestions');
    bindChk('#cfg-gsafe', 'google_safe_search');
    bindChk('#cfg-adblock', 'adblock_enabled');
    bindChk('#cfg-popups', 'block_popups');
    bindChk('#cfg-gaming', 'gaming_eco_mode');
    bindChk('#cfg-fast-boot', 'fast_startup_boost');
    bindChk('#cfg-auto-upd', 'auto_check_updates');
    const cuEl = vp.querySelector('#cfg-check-upd'); if (cuEl) cuEl.onclick = () => ipc('check_updates');
    const owEl = vp.querySelector('#cfg-open-welcome'); if (owEl) owEl.onclick = () => { welcomeStep = 0; ipc('navigate', { input: 'ferrum://welcome' }); };
    const zEl = vp.querySelector('#cfg-zoom'); if (zEl) zEl.onchange = () => ipc('update_config', { patch: { default_zoom: parseFloat(zEl.value) } });
    const uiLangEl = vp.querySelector('#cfg-uilang'); if (uiLangEl) uiLangEl.onchange = () => ipc('update_config', { patch: { ui_language: uiLangEl.value } });
    const lEl = vp.querySelector('#cfg-glang'); if (lEl) lEl.onchange = () => ipc('update_config', { patch: { google_language: lEl.value } });
    const mEl = vp.querySelector('#cfg-mem'); if (mEl) mEl.onchange = () => ipc('update_config', { patch: { memory_saver_minutes: parseInt(mEl.value, 10) } });
    const snEl = vp.querySelector('#cfg-sleep-now'); if (snEl) snEl.onclick = () => ipc('hibernate_inactive');
    const sEl = vp.querySelector('#cfg-startup'); if (sEl) sEl.onchange = () => ipc('update_config', { patch: { startup_mode: sEl.value } });
    const suSave = vp.querySelector('#cfg-startup-url-save');
    if (suSave) suSave.onclick = () => {
      const inp = vp.querySelector('#cfg-startup-url');
      if (inp && inp.value.trim()) {
        ipc('update_config', { patch: { startup_url: inp.value.trim() } });
        showToast('URL de démarrage enregistrée');
      }
    };
    const vEl = vp.querySelector('#cfg-open-vault'); if (vEl) vEl.onclick = () => ipc('navigate', { input: 'ferrum://passwords' });
    const cEl = vp.querySelector('#cfg-clear-data'); if (cEl) cEl.onclick = () => ipc('clear_browsing_data');
    const rEl = vp.querySelector('#cfg-reset-all'); if (rEl) rEl.onclick = () => ipc('reset_settings');
    const dEl = vp.querySelector('#cfg-dl-dir'); if (dEl) dEl.onclick = () => ipc('choose_download_dir');
    const doEl = vp.querySelector('#cfg-dl-open'); if (doEl) doEl.onclick = () => ipc('open_download_dir');
    const dwEl = vp.querySelector('#cfg-default-win'); if (dwEl) dwEl.onclick = () => ipc('open_default_apps');
    const rescan = vp.querySelector('#imp-rescan'); if (rescan) rescan.onclick = () => ipc('detect_browsers');
    const impHtml = vp.querySelector('#imp-bm-html'); if (impHtml) impHtml.onclick = () => ipc('import_bookmarks_html');
    const impCsv = vp.querySelector('#imp-csv-btn'); if (impCsv) impCsv.onclick = () => ipc('import_passwords_csv');
    const expCsv = vp.querySelector('#exp-csv-btn'); if (expCsv) expCsv.onclick = () => ipc('export_passwords_csv');
    vp.querySelectorAll('.cfg-imp-go').forEach(btn => {
      btn.onclick = () => {
        const bm = vp.querySelector('#imp-opt-bm');
        const hi = vp.querySelector('#imp-opt-hist');
        const ex = vp.querySelector('#imp-opt-ext');
        ipc('import_browser_data', {
          browser_id: btn.dataset.bid,
          bookmarks: bm ? bm.checked : true,
          history: hi ? hi.checked : true,
          extensions: ex ? ex.checked : true
        });
      };
    });
  }

  function renderAboutPage(vp) {
    const u = state.update || {};
    const curVer = u.current_version || '2.1.0';
    const info = u.available;
    const isChecking = u.status === 'checking';
    const isAvail = u.status === 'available' && !!info;
    const isDl = u.status === 'downloading' && !!info;
    const isInst = u.status === 'installing' && !!info;
    const isUpToDate = u.status === 'up_to_date';
    const isErr = u.status === 'error';
    const { rec, tot, spd, pct } = updateProgressMetrics(u);

    const statusBox = isAvail
      ? `<div style="display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;text-align:left;padding:13px 16px;border-radius:12px;background:rgba(16,185,129,0.12);border:1px solid rgba(16,185,129,0.38);margin:18px 0;">
           <div>
             <div style="font-weight:700;color:#10b981;font-size:13.5px;">Nouvelle version Ferrum v${esc(info.version)} disponible !</div>
             <div style="font-size:12px;color:var(--text-secondary);margin-top:2px;">Mise à jour directe depuis GitHub • Installation silencieuse + redémarrage automatique</div>
           </div>
           <button class="btn btn-primary btn-sm" id="about-upd-install" style="background:#10b981;border-color:#10b981;color:#fff;">Mettre à jour en 1 clic</button>
         </div>`
      : (isDl || isInst)
        ? `<div style="text-align:left;padding:13px 16px;border-radius:12px;background:var(--bg-hover);border:1px solid var(--border);margin:18px 0;">
             <div style="display:flex;justify-content:space-between;font-size:12.5px;font-weight:600;margin-bottom:7px;">
               <span>${isInst ? `Installation de Ferrum v${esc(info.version)}...` : `Téléchargement de Ferrum v${esc(info.version)}...`}</span>
               <span id="about-upd-stats" style="color:#10b981;font-variant-numeric:tabular-nums;">${isInst ? '100%' : `${pct.toFixed(1)}% • ${formatBytes(rec)} / ${formatBytes(tot)}${spd > 256 ? ' • ' + formatSpeed(spd) : ''}`}</span>
             </div>
             <div class="upd-progress-track"><div class="upd-progress-fill" id="about-upd-fill" style="width:${isInst ? '100' : pct.toFixed(1)}%;"></div></div>
           </div>`
        : `<div style="display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;text-align:left;padding:12px 16px;border-radius:12px;background:var(--bg-hover);border:1px solid var(--border);margin:18px 0;">
             <div>
               <div style="font-weight:600;font-size:13px;color:${isErr ? 'var(--danger)' : 'var(--text-primary)'};">
                 ${isChecking ? 'Vérification des mises à jour sur GitHub...' : isUpToDate ? `Ferrum v${esc(curVer)} est à jour ✓` : isErr ? esc(u.error || 'Erreur réseau') : 'Mises à jour automatiques GitHub actives'}
               </div>
               <div style="font-size:11.5px;color:var(--text-secondary);margin-top:2px;">Dépôt officiel : github.com/Sil-FK/ferrum</div>
             </div>
             <button class="btn btn-sm" id="about-upd-check" ${isChecking ? 'disabled' : ''}>${ic('reload', 'ic ic-sm')} ${isChecking ? 'Vérification...' : 'Vérifier les mises à jour'}</button>
           </div>`;

    vp.innerHTML = `
      <div class="page-shell" style="max-width:640px;">
        <div class="card" style="text-align:center;padding:34px 24px;">
          <div style="margin-bottom:14px;">
            <img src="${esc(getFerrumLogoSrc())}" width="72" height="72" alt="Ferrum" style="border-radius:50%;display:inline-block;" />
          </div>
          <h1 style="justify-content:center;margin-bottom:6px;">Ferrum</h1>
          <div style="color:var(--text-secondary);margin-bottom:6px;">Version ${esc(curVer)} • Propulsé par Rust + Chromium WebView2</div>
          <div style="font-size:13px;font-weight:600;color:var(--accent);margin-bottom:16px;">Développé par Sil-FK</div>
          <div style="display:flex;justify-content:center;gap:8px;flex-wrap:wrap;margin-bottom:6px;">
            <span class="pill-tag pill-blue">Recherche 100% Google</span>
            <span class="pill-tag pill-green">Anti-Piratage AES-256</span>
            <span class="pill-tag">Mode Jeu 0% CPU/GPU</span>
            <span class="pill-tag">Mises à jour GitHub 1 clic</span>
          </div>
          ${statusBox}
          <div style="color:var(--text-secondary);font-size:12.5px;line-height:1.6;margin-bottom:14px;">
            Conçu par <strong>Sil-FK</strong> pour être ultra-rapide, léger et fluide au quotidien, sans télémétrie ni surcharge mémoire.
          </div>
          <button class="btn btn-sm" id="about-open-gh">${ic('detach', 'ic ic-sm')} Ouvrir github.com/Sil-FK/ferrum</button>
        </div>
      </div>
    `;
    const chk = vp.querySelector('#about-upd-check');
    if (chk) chk.onclick = () => ipc('check_updates');
    const inst = vp.querySelector('#about-upd-install');
    if (inst) inst.onclick = () => openUpdateModal();
    const gh = vp.querySelector('#about-open-gh');
    if (gh) gh.onclick = () => ipc('new_tab', { url: u.repo_url || 'https://github.com/Sil-FK/ferrum' });
  }

  function renderHistoryPage(vp) {
    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <h1>${ic('history', 'ic ic-lg')} Historique</h1>
          <button class="btn btn-danger" id="h-clear">${ic('trash', 'ic ic-sm')} Tout effacer</button>
        </div>
        <input class="input-field" id="h-search" placeholder="Rechercher dans l'historique..." style="margin-bottom:14px;" />
        <div id="h-list"></div>
      </div>
    `;
    vp.querySelector('#h-clear').onclick = () => ipc('clear_history');
    const draw = (q = '') => {
      const ql = q.toLowerCase();
      const items = state.history.filter(h => !ql || h.title.toLowerCase().includes(ql) || h.url.toLowerCase().includes(ql));
      const el = vp.querySelector('#h-list');
      el.innerHTML = items.slice(0, 150).map(h => `
        <div class="list-row" style="cursor:pointer;" data-url="${esc(h.url)}">
          <div class="list-main">
            <div class="list-title">${esc(h.title)}</div>
            <div class="list-sub">${esc(h.url)} • ${esc(formatTime(h.visited_at))} (${h.visit_count}x)</div>
          </div>
          <button class="icon-btn h-del" data-id="${esc(h.id)}" style="width:28px;height:28px;">${ic('close', 'ic ic-sm')}</button>
        </div>
      `).join('') || '<div class="card" style="text-align:center;color:var(--text-secondary);padding:28px;">Historique vide.</div>';
      el.querySelectorAll('.list-row[data-url]').forEach(r => r.onclick = (e) => {
        if (!e.target.closest('.h-del')) ipc('navigate', { input: r.dataset.url });
      });
      el.querySelectorAll('.h-del').forEach(b => b.onclick = (e) => { e.stopPropagation(); ipc('delete_history', { id: b.dataset.id }); });
    };
    draw();
    vp.querySelector('#h-search').oninput = (e) => draw(e.target.value);
  }

  function renderBookmarksPage(vp) {
    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <h1>${ic('bookmark', 'ic ic-lg')} Favoris et signets</h1>
          <button class="btn btn-primary" id="bm-add-btn">${ic('plus', 'ic ic-sm')} Nouveau favori</button>
        </div>
        <input class="input-field" id="bm-search" placeholder="Rechercher dans les favoris..." style="margin-bottom:14px;" />
        <div id="bm-list"></div>
      </div>
    `;
    vp.querySelector('#bm-add-btn').onclick = () => openBookmarkModal(null);
    const draw = (q = '') => {
      const ql = q.toLowerCase();
      const items = state.bookmarks.filter(b => !ql || b.title.toLowerCase().includes(ql) || b.url.toLowerCase().includes(ql));
      const el = vp.querySelector('#bm-list');
      el.innerHTML = items.map(b => `
        <div class="list-row bm-page-row" draggable="true" data-id="${esc(b.id)}" style="cursor:default;" data-url="${esc(b.url)}">
          <div class="list-main">
            <div class="list-title">${esc(b.title)} ${b.on_bar ? '<span class="pill-tag pill-blue" style="margin-left:6px;">Barre</span>' : ''}</div>
            <div class="list-sub">${esc(b.url)}</div>
          </div>
          <div class="list-actions">
            <button class="btn btn-sm bm-edit" data-id="${esc(b.id)}">${ic('edit', 'ic ic-sm')} Renommer</button>
            <button class="btn btn-danger btn-sm bm-del" data-id="${esc(b.id)}">Supprimer</button>
          </div>
        </div>
      `).join('') || '<div class="card" style="text-align:center;color:var(--text-secondary);padding:28px;">Aucun favori.</div>';
      let dragRowId = null;
      el.querySelectorAll('.bm-page-row').forEach(r => {
        r.ondragstart = () => { dragRowId = r.dataset.id; r.style.opacity = '0.5'; };
        r.ondragend = () => { r.style.opacity = ''; el.querySelectorAll('.bm-page-row').forEach(x => x.style.borderColor = ''); };
        r.ondragover = (e) => { e.preventDefault(); r.style.borderColor = 'var(--accent)'; };
        r.ondragleave = () => { r.style.borderColor = ''; };
        r.ondrop = (e) => {
          e.preventDefault();
          r.style.borderColor = '';
          const targetId = r.dataset.id;
          if (!dragRowId || dragRowId === targetId) return;
          const ids = state.bookmarks.map(x => x.id);
          const fromIdx = ids.indexOf(dragRowId);
          const toIdx = ids.indexOf(targetId);
          if (fromIdx >= 0 && toIdx >= 0) {
            ids.splice(fromIdx, 1);
            ids.splice(toIdx, 0, dragRowId);
            ipc('apply_bookmark_order', { ids });
          }
        };
      });
      el.querySelectorAll('.list-row[data-url]').forEach(r => r.onclick = (e) => {
        if (!e.target.closest('.bm-del') && !e.target.closest('.bm-edit')) ipc('navigate', { input: r.dataset.url });
      });
      el.querySelectorAll('.bm-edit').forEach(b => b.onclick = (e) => {
        e.stopPropagation();
        const bm = state.bookmarks.find(x => x.id === b.dataset.id);
        if (bm) openBookmarkModal(bm);
      });
      el.querySelectorAll('.bm-del').forEach(b => b.onclick = (e) => { e.stopPropagation(); ipc('delete_bookmark', { id: b.dataset.id }); });
    };
    draw();
    vp.querySelector('#bm-search').oninput = (e) => draw(e.target.value);
  }

  function buildDownloadCardHtml(d, compact = false) {
    const ft = dlFileTypeStyle(d.filename);
    const pctFloat = dlPercentFloat(d);
    const pctLbl = dlPercentLabel(d);
    const meta = dlStatusMeta(d);
    const isAct = d.status === 'downloading';
    const isPaused = d.status === 'paused';
    const isDone = d.status === 'completed';
    const isCanceledOrFail = d.status === 'canceled' || d.status === 'failed';

    const pillCls = isDone
      ? 'pill-green'
      : isAct
        ? 'pill-blue'
        : isPaused
          ? 'dl-pill-warn'
          : 'dl-pill-red';
    const pillTxt = isDone
      ? 'Terminé'
      : isAct
        ? (pctLbl || 'En cours')
        : isPaused
          ? (pctLbl ? `Pause · ${pctLbl}` : 'En pause')
          : d.status === 'canceled'
            ? 'Annulé'
            : 'Interrompu';

    const showBar = isAct || isPaused;
    const fillCls = isPaused
      ? 'dl-progress-fill paused'
      : pctFloat >= 0
        ? 'dl-progress-fill'
        : 'dl-progress-fill indeterminate';
    const fillWidth = pctFloat >= 0 ? pctFloat.toFixed(1) + '%' : '38%';
    const cardCls = 'dl-card' + (isAct ? ' dl-card-active' : (isPaused ? ' dl-card-paused' : ''));
    const realSizeTag = (d.total_bytes || d.bytes_received) > 0
      ? formatBytes(d.total_bytes || d.bytes_received)
      : '';
    const etaTxt = isAct ? formatEta(d.bytes_received, d.total_bytes, d.speed_bps) : '';

    return `
      <div class="${cardCls}" data-dl-card="${esc(d.id)}">
        <div class="dl-card-row">
          <div class="dl-file-badge" style="background:${ft.bg};color:${ft.fg};${compact ? 'width:28px;height:28px;font-size:9.5px;' : ''}">${esc(ft.tag)}</div>
          <div class="dl-card-info">
            <div class="dl-card-name" title="${esc(d.filename)}">${esc(d.filename)}</div>
            <div class="dl-card-sub">
              ${compact
                ? `<span class="dl-live-meta">${esc(meta)}</span>`
                : `<span>${esc(domainOf(d.url) || formatTime(d.started_at))}</span>${realSizeTag && isDone ? ` • <strong>${esc(realSizeTag)}</strong>` : ''}${isCanceledOrFail ? ` • <span class="dl-live-meta">${esc(meta)}</span>` : ''}`
              }
            </div>
          </div>
          ${!compact ? `<span class="pill-tag ${pillCls} dl-status-pill">${esc(pillTxt)}</span>` : ''}
          <div class="list-actions">
            ${isAct ? `<button class="btn btn-sm dl-pause" data-id="${esc(d.id)}" title="Mettre en pause">${ic('pause', 'ic ic-sm')}${compact ? '' : ' Pause'}</button>` : ''}
            ${isPaused ? `<button class="btn btn-primary btn-sm dl-resume" data-id="${esc(d.id)}" title="Reprendre le téléchargement">${ic('play', 'ic ic-sm')}${compact ? '' : ' Reprendre'}</button>` : ''}
            ${(isAct || isPaused) ? `<button class="btn btn-danger btn-sm dl-cancel" data-id="${esc(d.id)}" title="Annuler le téléchargement">${ic('close', 'ic ic-sm')}${compact ? '' : ' Annuler'}</button>` : ''}
            ${isDone ? `<button class="btn ${compact ? '' : 'btn-primary'} btn-sm dl-open" data-path="${esc(d.path)}" title="Ouvrir le fichier">${compact ? ic('detach', 'ic ic-sm') : 'Ouvrir'}</button>` : ''}
            ${isDone ? `<button class="btn btn-sm dl-dir" data-path="${esc(d.path)}" title="Afficher dans le dossier">${ic('folder', 'ic ic-sm')}${compact ? '' : ' Dossier'}</button>` : ''}
            ${isCanceledOrFail && d.can_resume ? `<button class="btn btn-primary btn-sm dl-resume" data-id="${esc(d.id)}" title="Reprendre">${ic('play', 'ic ic-sm')}${compact ? '' : ' Reprendre'}</button>` : ''}
            ${isCanceledOrFail ? `<button class="btn ${d.can_resume ? '' : 'btn-primary'} btn-sm dl-retry" data-url="${esc(d.url)}" title="Relancer">${ic('reload', 'ic ic-sm')}${compact ? '' : ' Relancer'}</button>` : ''}
            ${!compact && !isAct && !isPaused ? `<button class="btn btn-sm dl-copy" data-url="${esc(d.url)}" title="Copier le lien">${ic('copy', 'ic ic-sm')}</button>` : ''}
            ${!compact && !isAct && !isPaused ? `<button class="icon-btn dl-rm" data-id="${esc(d.id)}" title="Retirer de la liste" style="width:28px;height:28px;">${ic('close', 'ic ic-sm')}</button>` : ''}
          </div>
        </div>
        ${showBar && !compact ? `
          <div class="dl-metrics-bar">
            <div class="dl-metrics-left">
              <span class="dl-size-strong dl-live-size">${esc(dlSizeLabel(d))}</span>
              ${isAct ? `<span class="dl-speed-pill dl-live-speed">⚡ ${esc(formatSpeed(d.speed_bps))}</span>` : `<span class="pill-tag dl-pill-warn">En pause</span>`}
              <span class="dl-live-eta">${esc(etaTxt)}</span>
            </div>
            <span class="dl-pct-strong dl-live-pct ${isPaused ? 'paused' : ''}">${esc(pctLbl || '…')}</span>
          </div>
        ` : ''}
        ${showBar ? `
          <div class="dl-progress-track">
            <div class="${fillCls}" style="width:${fillWidth};"></div>
          </div>
        ` : ''}
      </div>
    `;
  }

  function bindDownloadCards(root) {
    root.querySelectorAll('.dl-pause').forEach(b => b.onclick = (e) => { e.stopPropagation(); ipc('pause_download', { id: b.dataset.id }); });
    root.querySelectorAll('.dl-resume').forEach(b => b.onclick = (e) => { e.stopPropagation(); ipc('resume_download', { id: b.dataset.id }); });
    root.querySelectorAll('.dl-cancel').forEach(b => b.onclick = (e) => { e.stopPropagation(); ipc('cancel_download', { id: b.dataset.id }); });
    root.querySelectorAll('.dl-open').forEach(b => b.onclick = () => ipc('open_download', { path: b.dataset.path }));
    root.querySelectorAll('.dl-dir').forEach(b => b.onclick = () => ipc('reveal_download', { path: b.dataset.path }));
    root.querySelectorAll('.dl-retry').forEach(b => b.onclick = () => ipc('retry_download', { url: b.dataset.url }));
    root.querySelectorAll('.dl-copy').forEach(b => b.onclick = () => copyText(b.dataset.url, 'Lien du téléchargement copié'));
    root.querySelectorAll('.dl-rm').forEach(b => b.onclick = () => ipc('remove_download', { id: b.dataset.id }));
  }

  function renderSideDownloadsList() {
    const el = document.getElementById('sp-dl-items');
    if (!el) return;
    if (!state.downloads.length) {
      el.innerHTML = '<div style="color:var(--text-secondary);text-align:center;padding:28px;font-size:12px;">Aucun téléchargement récent.</div>';
      return;
    }
    el.innerHTML = state.downloads.slice(0, 25).map(d => buildDownloadCardHtml(d, true)).join('');
    bindDownloadCards(el);
  }

  function updateDownloadsDashboardInPlace() {
    const spdEl = document.getElementById('dl-stat-speed');
    const progEl = document.getElementById('dl-stat-prog');
    const progSubEl = document.getElementById('dl-stat-prog-sub');
    if (!spdEl && !progEl) return;

    const active = state.downloads.filter(d => d.status === 'downloading');
    const paused = state.downloads.filter(d => d.status === 'paused');
    const totalBps = active.reduce((acc, d) => acc + (d.speed_bps || 0), 0);
    if (spdEl) {
      spdEl.textContent = active.length > 0 ? formatSpeed(totalBps) : '0.0 MB/s';
      spdEl.style.color = active.length > 0 && totalBps > 0 ? 'var(--accent)' : 'var(--text-primary)';
    }

    const tracked = active.concat(paused);
    if (tracked.length > 0) {
      const sumRec = tracked.reduce((a, d) => a + (d.bytes_received || 0), 0);
      const sumTot = tracked.reduce((a, d) => a + (d.total_bytes || 0), 0);
      if (progEl) {
        progEl.textContent = sumTot > 0
          ? `${((sumRec / sumTot) * 100).toFixed(1)}%`
          : formatBytes(sumRec);
      }
      if (progSubEl) {
        progSubEl.textContent = sumTot > 0
          ? `${formatBytes(sumRec)} / ${formatBytes(sumTot)}`
          : 'Taille totale en attente...';
      }
    } else {
      const done = state.downloads.filter(d => d.status === 'completed');
      const totalDone = done.reduce((a, d) => a + (d.total_bytes || d.bytes_received || 0), 0);
      if (progEl) progEl.textContent = formatBytes(totalDone);
      if (progSubEl) progSubEl.textContent = `${done.length} fichier(s) terminé(s)`;
    }
  }

  function updateDownloadsProgressInPlace() {
    updateDownloadsDashboardInPlace();
    state.downloads.forEach(d => {
      document.querySelectorAll(`[data-dl-card="${CSS.escape(d.id)}"]`).forEach(card => {
        const metaEl = card.querySelector('.dl-live-meta');
        if (metaEl) metaEl.textContent = dlStatusMeta(d);
        const sizeEl = card.querySelector('.dl-live-size');
        if (sizeEl) sizeEl.textContent = dlSizeLabel(d);
        const speedEl = card.querySelector('.dl-live-speed');
        if (speedEl && d.status === 'downloading') {
          speedEl.textContent = '⚡ ' + formatSpeed(d.speed_bps);
        }
        const etaEl = card.querySelector('.dl-live-eta');
        if (etaEl && d.status === 'downloading') {
          etaEl.textContent = formatEta(d.bytes_received, d.total_bytes, d.speed_bps);
        }
        const pf = dlPercentFloat(d);
        const pctLbl = dlPercentLabel(d);
        const pctEl = card.querySelector('.dl-live-pct');
        if (pctEl) pctEl.textContent = pctLbl || '…';

        const fill = card.querySelector('.dl-progress-fill');
        if (fill && (d.status === 'downloading' || d.status === 'paused')) {
          if (pf >= 0) {
            fill.classList.remove('indeterminate');
            fill.style.width = pf.toFixed(1) + '%';
          } else {
            fill.classList.add('indeterminate');
          }
        }
        const pill = card.querySelector('.dl-status-pill');
        if (pill && d.status === 'downloading') {
          pill.textContent = pctLbl || 'En cours';
        }
      });
    });
  }

  function renderDownloadsPage(vp) {
    dlReadyUnseen = false;
    updateDownloadButtonRing();
    const activeCnt = state.downloads.filter(d => d.status === 'downloading').length;
    const pausedCnt = state.downloads.filter(d => d.status === 'paused').length;
    const doneCnt = state.downloads.filter(d => d.status === 'completed').length;
    const failCnt = state.downloads.filter(d => d.status === 'failed' || d.status === 'canceled').length;

    vp.innerHTML = `
      <div class="page-shell">
        <div class="page-header">
          <div>
            <h1>${ic('download', 'ic ic-lg')} Téléchargements</h1>
            <div style="margin-top:5px;color:var(--text-secondary);font-size:12.5px;">
              Dossier : <span class="selectable">${esc(state.config.download_dir || 'Téléchargements')}</span>
            </div>
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            ${activeCnt > 0 ? `<button class="btn" id="dl-pause-all">${ic('pause', 'ic ic-sm')} Tout pauser</button>` : ''}
            ${pausedCnt > 0 ? `<button class="btn btn-primary" id="dl-resume-all">${ic('play', 'ic ic-sm')} Tout reprendre</button>` : ''}
            <button class="btn" id="dl-open-dir">${ic('folder', 'ic ic-sm')} Ouvrir le dossier</button>
            <button class="btn btn-danger" id="dl-clear">${ic('trash', 'ic ic-sm')} Effacer terminés</button>
          </div>
        </div>

        <div class="dl-stats-grid">
          <div class="dl-stat-box">
            <span class="dl-stat-label">Vitesse réseau en direct</span>
            <span class="dl-stat-val" id="dl-stat-speed">0.0 MB/s</span>
            <span class="dl-stat-sub">${activeCnt > 0 ? `${activeCnt} téléchargement(s) actif(s)` : 'Aucun transfert actif'}</span>
          </div>
          <div class="dl-stat-box">
            <span class="dl-stat-label">${(activeCnt + pausedCnt) > 0 ? 'Progression totale' : 'Volume téléchargé'}</span>
            <span class="dl-stat-val" id="dl-stat-prog">—</span>
            <span class="dl-stat-sub" id="dl-stat-prog-sub"></span>
          </div>
          <div class="dl-stat-box">
            <span class="dl-stat-label">Résumé</span>
            <span class="dl-stat-val">${doneCnt} terminé${doneCnt > 1 ? 's' : ''}</span>
            <span class="dl-stat-sub">${activeCnt} en cours • ${pausedCnt} en pause • ${failCnt} annulé(s)</span>
          </div>
        </div>

        <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-bottom:14px;">
          <input class="input-field" id="dl-search" value="${esc(dlSearchQuery)}" placeholder="Rechercher un fichier ou un site..." style="flex:1;min-width:200px;" />
          <div style="display:flex;gap:5px;flex-wrap:wrap;">
            ${[
              ['all', `Tous (${state.downloads.length})`],
              ['downloading', `En cours (${activeCnt})`],
              ['paused', `En pause (${pausedCnt})`],
              ['completed', `Terminés (${doneCnt})`],
              ['failed', `Annulés / Échoués (${failCnt})`]
            ].map(([k, lbl]) => `<button class="btn btn-sm btn-pill ${dlFilter === k ? 'btn-primary' : ''}" data-dlf="${k}">${lbl}</button>`).join('')}
          </div>
        </div>

        <div id="dl-page-list"></div>
      </div>
    `;

    const drawDlList = () => {
      const ql = dlSearchQuery.toLowerCase();
      const items = state.downloads.filter(d => {
        if (dlFilter === 'failed') {
          if (d.status !== 'failed' && d.status !== 'canceled') return false;
        } else if (dlFilter !== 'all' && d.status !== dlFilter) {
          return false;
        }
        if (!ql) return true;
        return (d.filename || '').toLowerCase().includes(ql) || (d.url || '').toLowerCase().includes(ql);
      });
      const listEl = vp.querySelector('#dl-page-list');
      if (!items.length) {
        listEl.innerHTML = `<div class="card" style="text-align:center;color:var(--text-secondary);padding:34px;">Aucun téléchargement dans cette catégorie.</div>`;
        return;
      }
      listEl.innerHTML = items.map(d => buildDownloadCardHtml(d, false)).join('');
      bindDownloadCards(listEl);
    };

    const paBtn = vp.querySelector('#dl-pause-all');
    if (paBtn) paBtn.onclick = () => ipc('pause_all_downloads');
    const raBtn = vp.querySelector('#dl-resume-all');
    if (raBtn) raBtn.onclick = () => ipc('resume_all_downloads');
    vp.querySelector('#dl-open-dir').onclick = () => ipc('open_download_dir');
    vp.querySelector('#dl-clear').onclick = () => ipc('clear_finished_downloads');
    vp.querySelector('#dl-search').oninput = (e) => { dlSearchQuery = e.target.value; drawDlList(); };
    vp.querySelectorAll('[data-dlf]').forEach(b => b.onclick = () => { dlFilter = b.dataset.dlf; renderViewport(true); });
    drawDlList();
    updateDownloadsDashboardInPlace();
  }

  // =========================================================================
  // MODALS
  // =========================================================================
  let modalPersistent = false;
  let modalBackdropMouseDown = false;

  function closeModal() {
    const bd = document.getElementById('modal-backdrop');
    if (!bd.classList.contains('hidden')) {
      bd.classList.add('hidden');
      modalPersistent = false;
      ipc('modal_state', { open: false });
    }
  }

  function showModal(html, onBind, opts = {}) {
    const bd = document.getElementById('modal-backdrop');
    const box = document.getElementById('modal-content');
    // Form modals (Nouveau favori, Modifier, Identifiant, Profil, Mot de passe maître...) stay safely open
    // even if you touch/click outside — close explicitly with Annuler, ×, Enregistrer, or Échap!
    modalPersistent = opts.persistent !== undefined ? !!opts.persistent : /<(input|textarea|select)\b/i.test(html);
    box.innerHTML = `<button type="button" class="modal-close-x" id="modal-close-x" title="Fermer">${ic('close', 'ic ic-sm')}</button>` + html;
    const xBtn = box.querySelector('#modal-close-x');
    if (xBtn) xBtn.onclick = closeModal;
    bd.classList.remove('hidden');
    ipc('modal_state', { open: true });
    onBind(box, closeModal);
  }

  function openMasterPasswordModal() {
    showModal(`
      <h3>${ic('shield')} Activer le Mot de passe Maître</h3>
      <div style="font-size:12.5px;color:var(--text-secondary);line-height:1.5;margin-bottom:14px;">
        <strong>Anti-Piratage :</strong> tes mots de passe seront re-chiffrés avec <strong>PBKDF2-HMAC-SHA256 (250 000 tours) + AES-256-GCM</strong> et la clé sur le disque sera <strong>supprimée</strong>. Retiens bien ce mot de passe !
      </div>
      <div class="form-group"><label>Nouveau mot de passe maître (min. 6 caractères)</label><input class="input-field" id="mp-pass1" type="password" placeholder="Mot de passe fort..." /></div>
      <div class="form-group"><label>Confirmer le mot de passe maître</label><input class="input-field" id="mp-pass2" type="password" placeholder="Confirmer..." /></div>
      <div class="modal-actions">
        <button class="btn" id="mp-cancel">Annuler</button>
        <button class="btn btn-primary" id="mp-save">Activer la protection</button>
      </div>
    `, (box, close) => {
      const p1 = box.querySelector('#mp-pass1');
      const p2 = box.querySelector('#mp-pass2');
      setTimeout(() => p1.focus(), 30);
      box.querySelector('#mp-cancel').onclick = close;
      const save = () => {
        if (p1.value.length < 6) return showToast('Minimum 6 caractères requis');
        if (p1.value !== p2.value) return showToast('Les mots de passe ne correspondent pas');
        ipc('vault_set_master', { passphrase: p1.value });
        close();
      };
      box.querySelector('#mp-save').onclick = save;
      p2.onkeydown = (e) => { if (e.key === 'Enter') save(); };
    });
  }

  function openCredentialModal(existing, defaultUrl) {
    showModal(`
      <h3>${ic('key')} ${existing ? 'Modifier le mot de passe' : 'Ajouter un identifiant'}</h3>
      <div class="form-group"><label>Site Web</label><input class="input-field" id="m-url" value="${esc(existing ? existing.url : (defaultUrl && defaultUrl.startsWith('http') ? defaultUrl : 'https://'))}" placeholder="https://github.com" /></div>
      <div class="form-group"><label>Identifiant / Email</label><input class="input-field" id="m-user" value="${esc(existing ? existing.username : '')}" placeholder="nom@exemple.com" /></div>
      <div class="form-group"><label>Mot de passe</label>
        <div style="display:flex;gap:6px;">
          <input class="input-field" id="m-pass" type="text" value="${esc(existing ? existing.password : '')}" />
          <button class="btn btn-sm" id="m-gen" title="Générer">${ic('reload', 'ic ic-sm')}</button>
        </div>
      </div>
      <div class="form-group"><label>Notes (optionnel)</label><input class="input-field" id="m-notes" value="${esc(existing ? existing.notes : '')}" /></div>
      <div class="modal-actions">
        <button class="btn" id="m-cancel">Annuler</button>
        <button class="btn btn-primary" id="m-save">Enregistrer</button>
      </div>
    `, (box, close) => {
      box.querySelector('#m-cancel').onclick = close;
      box.querySelector('#m-gen').onclick = () => {
        const chars = 'abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!@#$%&*-_';
        let out = '';
        for (let i = 0; i < 18; i++) out += chars[Math.floor(Math.random() * chars.length)];
        box.querySelector('#m-pass').value = out;
      };
      box.querySelector('#m-save').onclick = () => {
        const url = box.querySelector('#m-url').value.trim();
        const username = box.querySelector('#m-user').value.trim();
        const password = box.querySelector('#m-pass').value;
        const notes = box.querySelector('#m-notes').value.trim();
        if (!url || !username || !password) return showToast('Remplis tous les champs requis');
        if (existing) ipc('update_credential', { id: existing.id, url, username, password, notes });
        else ipc('save_credential', { url, username, password, notes });
        close();
      };
    });
  }

  function openShortcutModal(existing) {
    showModal(`
      <h3>${ic(existing ? 'edit' : 'plus')} ${existing ? 'Renommer / Modifier le raccourci' : 'Ajouter un raccourci'}</h3>
      <div class="form-group"><label>Nom</label><input class="input-field" id="sc-title" value="${esc(existing ? existing.title : '')}" placeholder="Ex: YouTube" /></div>
      <div class="form-group"><label>Adresse URL</label><input class="input-field" id="sc-url" value="${esc(existing ? existing.url : '')}" placeholder="https://youtube.com" /></div>
      <div class="modal-actions">
        <button class="btn" id="sc-cancel">Annuler</button>
        <button class="btn btn-primary" id="sc-save">${existing ? 'Enregistrer' : 'Ajouter'}</button>
      </div>
    `, (box, close) => {
      box.querySelector('#sc-cancel').onclick = close;
      box.querySelector('#sc-save').onclick = () => {
        const title = box.querySelector('#sc-title').value.trim();
        let url = box.querySelector('#sc-url').value.trim();
        if (!title || !url) return;
        if (!/^https?:\/\//i.test(url)) url = 'https://' + url;
        if (existing) ipc('update_shortcut', { id: existing.id, title, url });
        else ipc('add_shortcut', { title, url });
        close();
      };
    });
  }

  function openBookmarkModal(existing) {
    const tab = activeTab();
    const defTitle = existing ? existing.title : (isRealWebTab(tab) ? tab.title : '');
    const defUrl = existing ? existing.url : (isRealWebTab(tab) ? tab.url : 'https://');
    const defBar = existing ? !!existing.on_bar : true;
    showModal(`
      <h3>${ic(existing ? 'edit' : 'star')} ${existing ? 'Renommer / Modifier le favori' : 'Nouveau favori'}</h3>
      <div class="form-group"><label>Nom du favori</label><input class="input-field" id="bm-title" value="${esc(defTitle)}" placeholder="Ex: YouTube" /></div>
      <div class="form-group"><label>Adresse URL</label><input class="input-field" id="bm-url" value="${esc(defUrl)}" placeholder="https://..." /></div>
      <div class="setting-row" style="padding:6px 0;border:none;">
        <span>Afficher dans la barre de favoris</span>
        <label class="switch"><input type="checkbox" id="bm-onbar" ${defBar ? 'checked' : ''} /><span class="slider"></span></label>
      </div>
      <div class="modal-actions">
        ${existing ? '<button class="btn btn-danger" id="bm-remove" style="margin-right:auto;">Supprimer</button>' : ''}
        <button class="btn" id="bm-cancel">Annuler</button>
        <button class="btn btn-primary" id="bm-save">Enregistrer</button>
      </div>
    `, (box, close) => {
      const tInp = box.querySelector('#bm-title');
      const uInp = box.querySelector('#bm-url');
      setTimeout(() => { if (tInp) { tInp.focus(); tInp.select(); } }, 25);
      box.querySelector('#bm-cancel').onclick = close;
      const rmBtn = box.querySelector('#bm-remove');
      if (rmBtn) rmBtn.onclick = () => { ipc('delete_bookmark', { id: existing.id }); close(); };
      const saveBm = () => {
        const title = tInp.value.trim();
        let url = uInp.value.trim();
        const on_bar = box.querySelector('#bm-onbar').checked;
        if (!title || !url) return showToast('Remplis le nom et l\'URL du favori');
        if (!/^https?:\/\//i.test(url)) url = 'https://' + url;
        if (existing) ipc('update_bookmark', { id: existing.id, title, url, on_bar });
        else ipc('add_bookmark', { title, url, folder: 'Barre', on_bar });
        close();
      };
      box.querySelector('#bm-save').onclick = saveBm;
      [tInp, uInp].forEach(el => {
        if (el) el.addEventListener('keydown', (ev) => { if (ev.key === 'Enter') saveBm(); });
      });
    }, { persistent: true });
  }

  function openAddProfileModal() {
    let chosenColor = '#34a853';
    const colors = ['#1a73e8', '#34a853', '#ea4335', '#9333ea', '#f59e0b', '#06b6d4'];
    showModal(`
      <h3>${ic('plus')} Ajouter un profil Google</h3>
      <div style="font-size:12.5px;color:var(--text-secondary);line-height:1.5;margin-bottom:14px;">
        Chaque profil possède sa propre session Google / YouTube / Gmail isolée, pour basculer entre tes comptes en 1 clic.
      </div>
      <div class="form-group"><label>Nom du profil</label><input class="input-field" id="np-name" placeholder="Ex: Travail, Gaming, Perso 2..." /></div>
      <div class="form-group">
        <label>Couleur du badge</label>
        <div style="display:flex;gap:8px;margin-top:4px;" id="np-colors">
          ${colors.map(c => `<button type="button" class="np-col-btn" data-col="${c}" style="width:28px;height:28px;border-radius:50%;border:${c === chosenColor ? '2.5px solid #fff' : '2px solid transparent'};background:${c};cursor:pointer;"></button>`).join('')}
        </div>
      </div>
      <div class="setting-row" style="padding:6px 0;border:none;">
        <span>Ouvrir la connexion Google directement</span>
        <label class="switch"><input type="checkbox" id="np-signin" checked /><span class="slider"></span></label>
      </div>
      <div class="modal-actions">
        <button class="btn" id="np-cancel">Annuler</button>
        <button class="btn btn-primary" id="np-create">Créer &amp; Ouvrir</button>
      </div>
    `, (box, close) => {
      const nInp = box.querySelector('#np-name');
      setTimeout(() => nInp.focus(), 30);
      box.querySelectorAll('.np-col-btn').forEach(b => {
        b.onclick = () => {
          chosenColor = b.dataset.col;
          box.querySelectorAll('.np-col-btn').forEach(x => x.style.border = x === b ? '2.5px solid #fff' : '2px solid transparent');
        };
      });
      box.querySelector('#np-cancel').onclick = close;
      const runCreate = () => {
        ipc('create_profile', {
          name: nInp.value.trim() || 'Profil Google',
          color: chosenColor,
          sign_in_google: box.querySelector('#np-signin').checked
        });
        close();
      };
      box.querySelector('#np-create').onclick = runCreate;
      nInp.onkeydown = (e) => { if (e.key === 'Enter') runCreate(); };
    });
  }

  function openProfileModal() {
    const ap = state.active_profile || {
      name: state.config.profile_name || '',
      email: state.config.profile_email || ''
    };
    showModal(`
      <h3>${ic('edit')} Personnaliser le profil</h3>
      <div class="form-group"><label>Nom du profil</label><input class="input-field" id="pm-name" value="${esc(ap.name || '')}" placeholder="Ex: Alex" /></div>
      <div class="form-group"><label>Email Google (optionnel)</label><input class="input-field" id="pm-email" value="${esc(ap.email || '')}" placeholder="mon.email@gmail.com" /></div>
      <div style="margin-bottom:12px;">
        <button class="btn btn-sm" id="pm-photo">${ic('upload', 'ic ic-sm')} Choisir une photo de profil</button>
      </div>
      <div class="modal-actions">
        <button class="btn" id="pm-cancel">Annuler</button>
        <button class="btn btn-primary" id="pm-save">Enregistrer</button>
      </div>
    `, (box, close) => {
      box.querySelector('#pm-cancel').onclick = close;
      box.querySelector('#pm-photo').onclick = () => ipc('pick_profile_avatar');
      box.querySelector('#pm-save').onclick = () => {
        const name = box.querySelector('#pm-name').value.trim() || 'Mon Profil';
        const email = box.querySelector('#pm-email').value.trim();
        ipc('update_config', { patch: { profile_name: name, profile_email: email } });
        close();
        showToast('Profil mis à jour');
      };
    });
  }

  function openQrCodeModal(url) {
    if (!url || url.startsWith('ferrum://')) return showToast('Ouvre une page web pour créer un QR code');
    const qrSrc = 'https://api.qrserver.com/v1/create-qr-code/?size=210x210&data=' + encodeURIComponent(url);
    showModal(`
      <h3>${ic('share')} QR Code de la page</h3>
      <div style="text-align:center;padding:12px 0;">
        <div style="display:inline-block;padding:12px;background:#fff;border-radius:12px;">
          <img src="${esc(qrSrc)}" width="210" height="210" alt="QR Code" style="display:block;" />
        </div>
        <div class="selectable" style="margin-top:10px;font-size:12px;color:var(--text-secondary);word-break:break-all;">${esc(url)}</div>
      </div>
      <div class="modal-actions">
        <button class="btn" id="qr-copy">${ic('copy', 'ic ic-sm')} Copier le lien</button>
        <button class="btn btn-primary" id="qr-close">Fermer</button>
      </div>
    `, (box, close) => {
      box.querySelector('#qr-copy').onclick = () => copyText(url, 'Lien copié');
      box.querySelector('#qr-close').onclick = close;
    });
  }

  // =========================================================================
  // FIND BAR & SAVE PASSWORD BANNER
  // =========================================================================
  function toggleFindBar(show) {
    findVisible = show;
    document.getElementById('find-bar').classList.toggle('hidden', !show);
    syncLayout(true);
    if (show) {
      const inp = document.getElementById('find-input');
      inp.focus();
      inp.select();
    }
  }

  function showSavePasswordBanner(data) {
    pendingSaveCred = data;
    document.getElementById('sp-domain').textContent = data.domain || domainOf(data.url);
    document.getElementById('sp-username').value = data.username || '';
    document.getElementById('sp-password').value = data.password || '';
    document.getElementById('sp-password').type = 'password';
    document.getElementById('save-password-bar').classList.remove('hidden');
    syncLayout(true);
  }

  function hideSavePasswordBanner() {
    pendingSaveCred = null;
    document.getElementById('save-password-bar').classList.add('hidden');
    syncLayout(true);
  }

  // =========================================================================
  // WIRE EVENTS & KEYBOARD SHORTCUTS
  // =========================================================================
  document.querySelectorAll('.resize-handle').forEach(h => {
    h.addEventListener('mousedown', (e) => { if (e.button === 0) ipc('win_resize', { dir: h.dataset.resize }); });
  });
  document.getElementById('drag-spacer').addEventListener('mousedown', (e) => {
    if (e.button === 0 && e.detail === 1) ipc('win_drag');
  });
  document.getElementById('drag-spacer').addEventListener('dblclick', () => ipc('win_max'));
  document.getElementById('win-min').onclick = () => ipc('win_min');
  document.getElementById('win-max').onclick = () => ipc('win_max');
  document.getElementById('win-close').onclick = () => ipc('win_close');

  document.getElementById('btn-tab-search').onclick = () => ipc('toggle_tab_search');
  document.getElementById('btn-profile').onclick = () => openSidePanel('profile');
  document.getElementById('brand-btn').onclick = () => ipc('navigate', { input: 'ferrum://newtab' });
  document.getElementById('btn-new-tab').onclick = () => ipc('new_tab', {});
  document.getElementById('btn-back').onclick = () => ipc('back');
  document.getElementById('btn-forward').onclick = () => ipc('forward');
  document.getElementById('btn-reload').onclick = () => ipc('reload');
  document.getElementById('btn-home').onclick = () => ipc('home');
  document.getElementById('btn-star').onclick = () => {
    const t = activeTab();
    if (!t || !isRealWebTab(t)) {
      openBookmarkModal(null);
      return;
    }
    const existing = state.bookmarks.find(b => b.url === t.url);
    if (existing) {
      openBookmarkModal(existing);
    } else {
      openBookmarkModal(null);
    }
  };
  document.getElementById('btn-zoom-pill').onclick = () => ipc('zoom', { delta: 0 });
  document.getElementById('btn-translate').onclick = () => ipc('translate_page', { lang: uiLang() });
  document.getElementById('btn-copy-url').onclick = () => {
    const t = activeTab();
    if (t && isRealWebTab(t)) copyText(t.url, 'Lien copié !');
  };
  document.getElementById('btn-ram-saver').onclick = () => ipc('hibernate_inactive');
  document.getElementById('btn-shield').onclick = () => {
    const next = !state.config.adblock_enabled;
    ipc('update_config', { patch: { adblock_enabled: next } });
    showToast(next ? 'Bouclier anti-pub activé' : 'Bouclier anti-pub désactivé');
  };
  document.getElementById('btn-omni-pass').onclick = () => {
    if (state.current_site_creds && state.current_site_creds.length === 1) {
      ipc('autofill_credential', { id: state.current_site_creds[0].id });
      showToast('Connexion rapide remplie');
    } else {
      openSidePanel('passwords');
    }
  };

  document.getElementById('btn-extensions').onclick = () => openSidePanel('extensions');
  document.getElementById('btn-downloads').onclick = () => openSidePanel('downloads');
  document.getElementById('btn-notes').onclick = () => openSidePanel('notes');
  document.getElementById('btn-passwords').onclick = () => openSidePanel('passwords');
  document.getElementById('btn-menu').onclick = () => openSidePanel('menu');
  const updPillEl = document.getElementById('btn-update-pill');
  if (updPillEl) updPillEl.onclick = () => openUpdateModal();
  const updNowEl = document.getElementById('upd-now-btn');
  if (updNowEl) updNowEl.onclick = () => ipc('install_update_now');
  const updInfoEl = document.getElementById('upd-info-btn');
  if (updInfoEl) updInfoEl.onclick = () => openUpdateModal();
  const updDismissEl = document.getElementById('upd-dismiss-btn');
  if (updDismissEl) updDismissEl.onclick = () => ipc('dismiss_update_banner');
  document.getElementById('sp-close').onclick = () => closeSidePanel();
  document.querySelectorAll('.sp-tab-btn').forEach(b => {
    b.onclick = () => {
      activeExtCardId = null;
      ipc('close_extension_popup_panel');
      activeSidePanel = b.dataset.panel;
      renderToolbar();
      renderSidePanel();
    };
  });

  const omniInput = document.getElementById('omnibox-input');
  omniInput.addEventListener('focus', () => {
    omniInput.select();
    if (omniInput.value.trim()) ipc('omnibox_query', { query: omniInput.value.trim() });
  });
  omniInput.addEventListener('blur', () => setTimeout(hideSuggestions, 150));
  omniInput.addEventListener('input', () => {
    selectedSugIndex = -1;
    const q = omniInput.value.trim();
    clearTimeout(omniboxTimer);
    if (!q) return hideSuggestions();
    omniboxTimer = setTimeout(() => ipc('omnibox_query', { query: q }), 100);
  });
  omniInput.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' && suggestions.length) {
      e.preventDefault(); selectedSugIndex = (selectedSugIndex + 1) % suggestions.length; renderSuggestions();
    } else if (e.key === 'ArrowUp' && suggestions.length) {
      e.preventDefault(); selectedSugIndex = (selectedSugIndex - 1 + suggestions.length) % suggestions.length; renderSuggestions();
    } else if (e.key === 'Escape') {
      hideSuggestions();
      const t = activeTab();
      omniInput.value = (t && t.url !== 'ferrum://newtab') ? t.url : '';
      omniInput.blur();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const chosen = selectedSugIndex >= 0 && suggestions[selectedSugIndex]
        ? (suggestions[selectedSugIndex].url || suggestions[selectedSugIndex].text)
        : omniInput.value.trim();
      hideSuggestions();
      omniInput.blur();
      if (chosen) ipc('navigate', { input: chosen });
    }
  });

  document.getElementById('sp-toggle-vis').onclick = () => {
    const p = document.getElementById('sp-password');
    p.type = p.type === 'password' ? 'text' : 'password';
  };
  document.getElementById('sp-save').onclick = () => {
    if (!pendingSaveCred) return;
    ipc('save_credential', {
      url: pendingSaveCred.url,
      username: document.getElementById('sp-username').value.trim(),
      password: document.getElementById('sp-password').value,
      notes: ''
    });
    hideSavePasswordBanner();
  };
  document.getElementById('sp-never').onclick = () => {
    if (pendingSaveCred) ipc('never_save_domain', { url: pendingSaveCred.url });
    hideSavePasswordBanner();
  };
  document.getElementById('sp-dismiss').onclick = () => hideSavePasswordBanner();

  const findInput = document.getElementById('find-input');
  findInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') ipc('find_in_page', { query: findInput.value, backward: e.shiftKey });
    else if (e.key === 'Escape') toggleFindBar(false);
  });
  document.getElementById('find-next').onclick = () => ipc('find_in_page', { query: findInput.value, backward: false });
  document.getElementById('find-prev').onclick = () => ipc('find_in_page', { query: findInput.value, backward: true });
  document.getElementById('find-close').onclick = () => toggleFindBar(false);

  window.addEventListener('keydown', (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    if (e.key === 'F12' || (ctrl && e.shiftKey && e.key.toLowerCase() === 'i')) { e.preventDefault(); ipc('open_devtools'); return; }
    if (e.key === 'F11') { e.preventDefault(); ipc('win_fullscreen'); return; }
    if (e.key === 'F5') { e.preventDefault(); ipc('reload'); return; }
    if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); ipc('back'); return; }
    if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); ipc('forward'); return; }
    if (e.altKey && e.key.toLowerCase() === 't') { e.preventDefault(); ipc('translate_page', { lang: uiLang() }); return; }
    if (e.key === 'Escape') {
      if (!document.getElementById('modal-backdrop').classList.contains('hidden')) closeModal();
      else if (state.is_fullscreen) ipc('win_fullscreen');
      else if (contextTabId !== null) hideTabContextBar();
      else if (findVisible) toggleFindBar(false);
      else if (activeSidePanel) closeSidePanel();
      return;
    }
    if (e.altKey && e.key.toLowerCase() === 'p') { e.preventDefault(); openSidePanel('passwords'); return; }
    if (e.altKey && e.key.toLowerCase() === 'd') { e.preventDefault(); const t = activeTab(); if (t) ipc('detach_tab', { id: t.id }); return; }
    if (!ctrl) return;
    const k = e.key.toLowerCase();
    if (k === 'o' && e.shiftKey) { e.preventDefault(); ipc('new_tab', { url: 'ferrum://bookmarks' }); }
    else if (k === 'a' && e.shiftKey) { e.preventDefault(); ipc('toggle_tab_search'); }
    else if (k === 't' && e.shiftKey) { e.preventDefault(); ipc('reopen_tab'); }
    else if (k === 't') { e.preventDefault(); ipc('new_tab', {}); }
    else if (k === 'n' && e.shiftKey) { e.preventDefault(); ipc('new_window', { incognito: true }); }
    else if (k === 'n') { e.preventDefault(); ipc('new_window', {}); }
    else if (k === 'q' && e.shiftKey) { e.preventDefault(); ipc('win_close'); }
    else if (e.key === 'Delete' && e.shiftKey) { e.preventDefault(); ipc('clear_browsing_data'); }
    else if (k === 'w') { e.preventDefault(); const t = activeTab(); if (t) ipc('close_tab', { id: t.id }); }
    else if (k === 'l') { e.preventDefault(); omniInput.focus(); omniInput.select(); }
    else if (k === 'f') { e.preventDefault(); toggleFindBar(true); }
    else if (k === 'h') { e.preventDefault(); ipc('new_tab', { url: 'ferrum://history' }); }
    else if (k === 'j') { e.preventDefault(); ipc('new_tab', { url: 'ferrum://downloads' }); }
    else if (k === 'd') { e.preventDefault(); ipc('toggle_bookmark'); }
    else if (k === 'b' && e.shiftKey) { e.preventDefault(); ipc('update_config', { patch: { show_bookmarks_bar: !state.config.show_bookmarks_bar } }); }
    else if (k === 'r') { e.preventDefault(); ipc('reload'); }
    else if (k === '=' || k === '+') { e.preventDefault(); ipc('zoom', { delta: 0.1 }); }
    else if (k === '-') { e.preventDefault(); ipc('zoom', { delta: -0.1 }); }
    else if (k === '0') { e.preventDefault(); ipc('zoom', { delta: 0 }); }
    else if (e.key === 'Tab') { e.preventDefault(); ipc('cycle_tab', { backward: e.shiftKey }); }
    else if (k >= '1' && k <= '9') { e.preventDefault(); ipc('switch_tab_index', { index: parseInt(k, 10) }); }
  });

  // Clean Copy/Cut/Paste context bar for inputs inside Chrome UI (Omnibox, Notes, Modals)
  document.addEventListener('contextmenu', (e) => {
    const inp = e.target && e.target.closest('input, textarea');
    if (!inp) return;
    e.preventDefault();
    contextTabId = -2;
    const bar = document.getElementById('tab-context-bar');
    bar.classList.remove('hidden');
    bar.innerHTML = `
      <button class="btn btn-sm" id="ic-copy">${ic('copy', 'ic ic-sm')} Copier</button>
      <button class="btn btn-sm" id="ic-paste">Coller</button>
      <button class="btn btn-sm" id="ic-all">Tout sélectionner</button>
      <button class="icon-btn" id="ic-close" style="margin-left:auto;width:26px;height:26px;">${ic('close', 'ic ic-sm')}</button>
    `;
    bar.querySelector('#ic-copy').onclick = () => {
      const sel = inp.value.substring(inp.selectionStart || 0, inp.selectionEnd || 0) || inp.value;
      copyText(sel, 'Copié');
      hideTabContextBar();
    };
    bar.querySelector('#ic-paste').onclick = () => {
      hideTabContextBar();
      if (navigator.clipboard && navigator.clipboard.readText) {
        navigator.clipboard.readText().then(txt => {
          if (!txt) return;
          inp.focus();
          const s = inp.selectionStart ?? inp.value.length;
          const en = inp.selectionEnd ?? inp.value.length;
          inp.value = inp.value.slice(0, s) + txt + inp.value.slice(en);
          inp.dispatchEvent(new Event('input', { bubbles: true }));
        }).catch(() => {});
      }
    };
    bar.querySelector('#ic-all').onclick = () => { inp.focus(); inp.select(); hideTabContextBar(); };
    bar.querySelector('#ic-close').onclick = () => hideTabContextBar();
    syncLayout(true);
  });

  // Clicking outside the floating extension popup or Tab Search dropdown inside the Chrome UI closes it (just like Chrome!)
  document.addEventListener('mousedown', (e) => {
    if (state.active_popup_ext_id && !e.target.closest('.ext-top-btn')) {
      ipc('close_extension_popup_panel');
    }
    if (state.tab_search_open && !e.target.closest('#btn-tab-search')) {
      ipc('close_tab_search');
    }
  }, true);

  const modalBackdropEl = document.getElementById('modal-backdrop');
  modalBackdropEl.addEventListener('mousedown', (e) => {
    modalBackdropMouseDown = (e.target.id === 'modal-backdrop');
  });
  modalBackdropEl.addEventListener('click', (e) => {
    if (e.target.id !== 'modal-backdrop') return;
    if (modalPersistent) {
      const box = document.getElementById('modal-content');
      if (box) {
        box.classList.remove('modal-nudge');
        void box.offsetWidth;
        box.classList.add('modal-nudge');
      }
      return;
    }
    if (modalBackdropMouseDown) closeModal();
  });

  // =========================================================================
  // RUST -> UI HOOKS (rAF-coalesced for locked 60+ FPS fluidity!)
  // =========================================================================
  let pendingState = null;
  let stateRafId = 0;
  let startupUiPaintedSent = false;
  function flushStateRender() {
    stateRafId = 0;
    if (!pendingState) return;
    const mergedFavCache = Object.assign({}, state.favicon_cache || {}, pendingState.favicon_cache || {});
    state = pendingState;
    state.favicon_cache = mergedFavCache;
    pendingState = null;
    renderTheme();
    applyStaticI18n();
    renderTabs();
    renderToolbar();
    renderUpdateUi();
    renderViewport(false);
    if (activeSidePanel) renderSidePanel();
    const bmBarEl = document.getElementById('bookmarks-bar');
    if (bmBarEl && !bmBarEl.clientWidth && state.config.show_bookmarks_bar) {
      requestAnimationFrame(() => renderBookmarksBar(true));
    }
    const tsBtnEl = document.getElementById('btn-tab-search');
    if (tsBtnEl) tsBtnEl.classList.toggle('active', !!state.tab_search_open);
    syncLayout();
    if (!startupUiPaintedSent && state.tabs && state.tabs.length > 0) {
      startupUiPaintedSent = true;
      requestAnimationFrame(() => ipc('ui_painted'));
    }
  }

  window.__ferrumState = function (nextState) {
    pendingState = nextState;
    if (!startupUiPaintedSent && nextState && nextState.tabs && nextState.tabs.length > 0) {
      if (stateRafId) {
        cancelAnimationFrame(stateRafId);
        stateRafId = 0;
      }
      flushStateRender();
      return;
    }
    if (!stateRafId) {
      stateRafId = requestAnimationFrame(flushStateRender);
    }
  };

  // Ultra-fast lightweight tab-only patch (skips re-serializing history/bookmarks/credentials/icons on title/loading updates!)
  window.__ferrumTabsPatch = function (tabs, activeTabId) {
    if (pendingState) {
      pendingState.tabs = tabs;
      pendingState.active_tab_id = activeTabId;
      return;
    }
    state.tabs = tabs;
    state.active_tab_id = activeTabId;
    renderTabs();
    const tab = activeTab();
    if (tab) {
      const reloadBtn = document.getElementById('btn-reload');
      if (reloadBtn) reloadBtn.innerHTML = tab.is_loading ? ic('close') : ic('reload');
      const omni = document.getElementById('omnibox-input');
      if (omni && document.activeElement !== omni) {
        omni.value = tab.url.startsWith('ferrum://') ? '' : tab.url;
      }
    }
  };

  window.__ferrumSuggestions = function (list) {
    suggestions = Array.isArray(list) ? list : [];
    renderSuggestions();
  };

  window.__ferrumPromptSavePassword = function (data) { showSavePasswordBanner(data); };
  window.__ferrumDownloadStarted = function () {
    dlReadyUnseen = false;
    updateDownloadButtonRing();
  };
  window.__ferrumDownloadsTick = function (list) {
    if (!Array.isArray(list)) return;
    state.downloads = list;
    updateDownloadButtonRing();
    updateDownloadsProgressInPlace();
  };
  window.__ferrumDownloadCompleted = function (_id, success) {
    if (success && activeSidePanel !== 'downloads') {
      dlReadyUnseen = true;
    }
    updateDownloadButtonRing();
  };
  window.__ferrumUpdateTick = function (nextUpd) {
    if (!nextUpd) return;
    state.update = nextUpd;
    renderUpdateUi();
  };
  window.__ferrumConfirmQuitDownloads = function (items) {
    const list = Array.isArray(items) && items.length
      ? items
      : state.downloads.filter(d => d.status === 'downloading' || d.status === 'paused');
    const count = list.length || 1;
    const shown = list.slice(0, 4).map(d => {
      const pct = dlPercentLabel(d);
      const sz = dlSizeLabel(d);
      const badge = d.status === 'paused' ? 'En pause' : (pct || 'En cours');
      return `
        <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;padding:7px 10px;border-radius:8px;background:var(--bg-hover);font-size:12px;">
          <span style="font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0;flex:1;" title="${esc(d.filename)}">${esc(d.filename)}</span>
          <span style="color:var(--text-secondary);white-space:nowrap;font-variant-numeric:tabular-nums;">${esc(sz)}</span>
          <span class="pill-tag ${d.status === 'paused' ? 'dl-pill-warn' : 'pill-blue'}" style="flex-shrink:0;">${esc(badge)}</span>
        </div>
      `;
    }).join('');
    const moreTxt = list.length > 4
      ? `<div style="font-size:11.5px;color:var(--text-secondary);text-align:center;margin-top:4px;">+ ${list.length - 4} autre(s) téléchargement(s)</div>`
      : '';
    showModal(`
      <h3 style="display:flex;align-items:center;gap:8px;">
        <span style="color:#f59e0b;display:inline-flex;">${ic('download', 'ic')}</span>
        ${count > 1 ? `${count} téléchargements en cours` : 'Téléchargement en cours'}
      </h3>
      <p style="font-size:13px;color:var(--text-secondary);line-height:1.5;margin:8px 0 12px;">
        Es-tu sûr de vouloir quitter Ferrum maintenant ? ${count > 1 ? 'Les téléchargements en cours seront annulés.' : 'Le téléchargement en cours sera annulé.'}
      </p>
      <div style="display:flex;flex-direction:column;gap:6px;margin-bottom:16px;">
        ${shown}
        ${moreTxt}
      </div>
      <div class="modal-actions" style="justify-content:space-between;flex-wrap:wrap;gap:8px;">
        <button class="btn btn-sm" id="qdl-view">${ic('download', 'ic ic-sm')} Voir les téléchargements</button>
        <div style="display:flex;gap:8px;">
          <button class="btn btn-primary" id="qdl-stay">Annuler</button>
          <button class="btn btn-danger" id="qdl-quit">Quitter et annuler</button>
        </div>
      </div>
    `, (box, close) => {
      const stayBtn = box.querySelector('#qdl-stay');
      if (stayBtn) {
        stayBtn.onclick = close;
        setTimeout(() => stayBtn.focus(), 20);
      }
      const viewBtn = box.querySelector('#qdl-view');
      if (viewBtn) {
        viewBtn.onclick = () => {
          close();
          ipc('new_tab', { url: 'ferrum://downloads' });
        };
      }
      const quitBtn = box.querySelector('#qdl-quit');
      if (quitBtn) {
        quitBtn.onclick = () => {
          quitBtn.disabled = true;
          ipc('confirm_quit_downloads');
        };
      }
    }, { persistent: false });
  };
  function applyBadgeDom(extId, entry) {
    const btn = document.querySelector(`.ext-top-btn[data-ext-id="${CSS.escape(extId)}"]`);
    if (!btn) return;
    const txt = entry && entry[0] ? String(entry[0]).slice(0, 4) : '';
    const bg = (entry && entry[1]) ? String(entry[1]) : '#1a73e8';
    let tc = (entry && entry[2]) ? String(entry[2]) : '';
    if (!tc) {
      const s = bg.trim().toLowerCase();
      if (s === '#f1f3f4' || s === '#fff' || s === '#ffffff' || s === 'white' || s === '#e8eaed') tc = '#1f1f1f';
      else {
        const rgb = s.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/);
        const hex = s.match(/^#([0-9a-f]{6})$/);
        let lum = 0;
        if (rgb) lum = 0.299 * (+rgb[1]) + 0.587 * (+rgb[2]) + 0.114 * (+rgb[3]);
        else if (hex) { const n = parseInt(hex[1], 16); lum = 0.299 * ((n >> 16) & 255) + 0.587 * ((n >> 8) & 255) + 0.114 * (n & 255); }
        tc = lum > 168 ? '#1f1f1f' : '#ffffff';
      }
    }
    let b = btn.querySelector('.ext-live-badge');
    if (txt) {
      btn.classList.add('has-badge');
      if (!b) {
        b = document.createElement('span');
        b.className = 'ext-live-badge';
        btn.appendChild(b);
      }
      b.textContent = txt;
      b.style.background = bg;
      b.style.color = tc;
      b.style.border = tc === '#1f1f1f' ? '1px solid rgba(0,0,0,0.16)' : 'none';
    } else {
      btn.classList.remove('has-badge');
      if (b) b.remove();
    }
  }
  window.__ferrumExtBadge = function (extId, text, color, textColor) {
    if (!state.ext_badges) state.ext_badges = {};
    const cur = state.ext_badges[extId] || ['', '#1a73e8', ''];
    if (text !== null && text !== undefined) cur[0] = String(text);
    if (color !== null && color !== undefined) cur[1] = String(color);
    if (textColor !== null && textColor !== undefined) cur[2] = String(textColor);
    state.ext_badges[extId] = cur;
    applyBadgeDom(extId, cur);
  };
  window.__ferrumSyncBadges = function (badgesMap) {
    state.ext_badges = badgesMap || {};
    document.querySelectorAll('.ext-top-btn[data-ext-id]').forEach(btn => {
      const id = btn.dataset.extId;
      applyBadgeDom(id, state.ext_badges[id]);
    });
  };
  window.__ferrumImportResult = function (summary) { lastImportSummary = summary; renderViewport(true); };
  window.__ferrumToast = function (msg) { showToast(msg); };
  let dropGhostEl = null;
  let lastDropSlotIdx = -1;
  window.__ferrumComputeDropSlot = function (localX) {
    const container = document.getElementById('tabs-container');
    if (!container) return state.tabs.length;
    const realTabs = Array.from(container.children).filter(c => c.classList.contains('tab') && !c.classList.contains('tab-drop-ghost'));
    for (let i = 0; i < realTabs.length; i++) {
      const r = realTabs[i].getBoundingClientRect();
      if (localX < r.left + r.width * 0.5) return i;
    }
    return realTabs.length;
  };
  window.__ferrumSetDropHighlight = function (active, localX, title) {
    const strip = document.getElementById('tab-strip');
    const container = document.getElementById('tabs-container');
    if (!strip || !container) return;
    if (active) {
      strip.classList.add('dock-target-active');
      const realTabs = Array.from(container.children).filter(c => c.classList.contains('tab') && !c.classList.contains('tab-drop-ghost'));
      let slotIdx = realTabs.length;
      for (let i = 0; i < realTabs.length; i++) {
        const r = realTabs[i].getBoundingClientRect();
        if (localX < r.left + r.width * 0.5) { slotIdx = i; break; }
      }
      if (!dropGhostEl) {
        dropGhostEl = document.createElement('div');
        dropGhostEl.className = 'tab-drop-ghost';
        dropGhostEl.textContent = title || 'Onglet';
        const refNode = realTabs[slotIdx] || null;
        container.insertBefore(dropGhostEl, refNode);
        void dropGhostEl.offsetWidth;
        dropGhostEl.classList.add('open');
        lastDropSlotIdx = slotIdx;
      } else {
        if (title && dropGhostEl.textContent !== title) dropGhostEl.textContent = title;
        if (slotIdx !== lastDropSlotIdx) {
          const refNode = realTabs[slotIdx] || null;
          if (refNode !== dropGhostEl) container.insertBefore(dropGhostEl, refNode);
          lastDropSlotIdx = slotIdx;
        }
      }
    } else {
      strip.classList.remove('dock-target-active');
      if (dropGhostEl) {
        const g = dropGhostEl;
        dropGhostEl = null;
        lastDropSlotIdx = -1;
        g.classList.remove('open');
        setTimeout(() => g.remove(), 145);
      }
    }
  };
  window.__ferrumSetDragPill = function () {
    // Keep Chrome-clean minimalist drag (no clunky floating blue banner over the toolbar!)
    const hint = document.getElementById('detach-hint');
    if (hint) hint.classList.add('hidden');
  };
  window.__ferrumEndTabDrag = function () {
    const hint = document.getElementById('detach-hint');
    if (hint) hint.classList.add('hidden');
    window.__ferrumSetDropHighlight(false, 0, '');
    if (dragTabState && dragTabState.el) {
      dragTabState.el.classList.remove('dragging', 'settling', 'tab-torn-out');
      dragTabState.el.style.transform = '';
    }
    dragTabState = null;
    setTimeout(() => { window.__ferrumJustDraggedTab = false; }, 120);
  };
  window.__ferrumShieldCount = function (tabCount, totalCount) {
    state.ads_blocked_tab = tabCount;
    state.config.total_ads_blocked = totalCount;
    const el = document.getElementById('shield-count');
    if (el && state.config.adblock_enabled) el.textContent = String(tabCount);
  };
  window.__ferrumGeneratedPassword = function (pw) {
    lastGeneratedPw = pw;
    const spEl = document.getElementById('sp-gen-pw');
    if (spEl) spEl.value = pw;
    const pageEl = document.getElementById('pw-gen-display');
    if (pageEl) pageEl.value = pw;
    showToast('Mot de passe fort généré');
  };
  window.__ferrumUiAction = function (action) {
    if (action === 'focus_omnibox') {
      requestAnimationFrame(() => { omniInput.focus(); omniInput.select(); });
    }
    else if (action === 'find') toggleFindBar(true);
    else if (action === 'passwords_panel') openSidePanel('passwords');
    else if (action === 'menu_panel') openSidePanel('menu');
    else if (action === 'tab_search') ipc('toggle_tab_search');
    else if (action === 'qr_code') { const t = activeTab(); if (t) openQrCodeModal(t.url); }
  };

  // Instant Frame-1 Hydration: if Rust pre-injected boot state in HTML, paint tabs/bookmarks/toolbar
  // synchronously right now (saves ~180-250ms of IPC round-trip latency on startup!)
  if (window.__FERRUM_BOOT_STATE__ && typeof window.__FERRUM_BOOT_STATE__ === 'object') {
    pendingState = window.__FERRUM_BOOT_STATE__;
    window.__FERRUM_BOOT_STATE__ = null;
    flushStateRender();
  }
  ipc('ready');
  syncLayout(false);
})();
