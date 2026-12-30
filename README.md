<p align="center">
  <img src="assets/ferrum-logo.png" width="110" alt="Ferrum Logo" />
</p>

# Ferrum

**Développé par Sil-FK**

![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust&logoColor=white)
![Developer](https://img.shields.io/badge/Developer-Sil--FK-1a73e8)
![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)
![Engine](https://img.shields.io/badge/Engine-WebView2%20Chromium%20%2B%20Rust-4285F4?logo=googlechrome&logoColor=white)
![Security](https://img.shields.io/badge/Password%20Vault-AES--256%20%2B%20DPAPI%20%2B%20PBKDF2-188038?logo=letsencrypt&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-blue)

**Ferrum** est un navigateur web moderne, ultra-rapide et léger développé par **Sil-FK** en **Rust** (`tao` + `wry` / Chromium WebView2), avec recherche **100% Google**, **Mode Jeu 0% CPU/GPU en arrière-plan**, **Multi-Profils Google**, **coffre-fort Anti-Piratage AES-256-GCM + DPAPI + PBKDF2-250k**, **bloqueur de publicités intégré**, **traducteur complet instantané**, **extensions Chrome natives** et **mises à jour automatiques en 1 clic**.

---

## ⬇️ Télécharger Ferrum (Windows 10 / 11 x64)

- **Installateur Windows (`.exe` recommandé)** : [Télécharger la dernière version (`Ferrum-Setup`)](https://github.com/Sil-FK/ferrum/releases/latest)
- **Lien direct `v2.1.6`** : [Ferrum-Setup-v2.1.6-Windows-x64.exe](https://github.com/Sil-FK/ferrum/releases/download/v2.1.6/Ferrum-Setup-v2.1.6-Windows-x64.exe) • [Version Portable `.zip`](https://github.com/Sil-FK/ferrum/releases/download/v2.1.6/Ferrum-v2.1.6-Windows-x64-Portable.zip) • [SHA256SUMS.txt](https://github.com/Sil-FK/ferrum/releases/download/v2.1.6/SHA256SUMS.txt)

> **Mises à jour automatiques intégrées** : Ferrum vérifie automatiquement les nouvelles releases sur `github.com/Sil-FK/ferrum`, affiche une notification en haut du navigateur et installe la mise à jour en **1 clic** (vérifiée par SHA-256) avec redémarrage automatique.

---

## ✨ Fonctionnalités principales

- **⚡ Vitesse Native Rust & Mode Jeu (0% CPU/GPU en arrière-plan)**
  - Shell natif ultra-léger en Rust (~25 Mo), démarrage instantané, mise en veille automatique des onglets inactifs et compression mémoire (`MemoryUsageLevel::Low`).
  - **Mode Jeu intégré** : dès que Ferrum passe en arrière-plan ou est réduit pendant un jeu, l'arbre complet de processus passe en priorité réduite (`BELOW_NORMAL_PRIORITY_CLASS`) avec libération immédiate du working set RAM, puis revient instantanément au premier plan.
- **👤 Multi-Profils Google & Synchronisation Auto**
  - Détecte automatiquement ton **compte Google connecté** (photo, nom, adresse Gmail) et l'affiche en haut à droite.
  - Crée et bascule en 1 clic entre plusieurs profils Google isolés (Perso, Travail, Gaming...) avec sessions séparées.
- **🔍 Recherche Exclusivement Google**
  - Barre d'adresse intelligente (**Omnibox**) : écriture immédiate dès l'ouverture d'un nouvel onglet, suggestions Google en temps réel combinées aux favoris et à l'historique, options SafeSearch et langue.
- **🔑 Coffre-fort Anti-Piratage (AES-256-GCM + DPAPI + PBKDF2-250k)**
  - Capture universelle des connexions (formulaires 1 étape et 2 étapes SPA) + remplissage automatique en 1 clic.
  - **Mode Mot de passe Maître Anti-Infostealer** : dérive la clé en mémoire via **PBKDF2-HMAC-SHA256 (250 000 tours)** et supprime toute clé du disque — impossible à extraire même en cas de piratage du PC.
  - Générateur de mots de passe forts + Import / Export CSV compatible Chrome.
- **🧩 Extensions Chrome Natives & Traducteur Instantané**
  - Compatible avec le **Chrome Web Store** (installation 1 clic ou import direct depuis Google Chrome) avec popups natifs intégrés dans le panneau latéral.
  - **Ferrum Translate** intégré : traduction complète en place (sans recharger la page, compatible YouTube, Reddit, GitHub, Shadow DOM, Trusted Types) dans 11 langues.
  - Extensions intégrées : 🛡️ **Ferrum Shield** (anti-pub/trackers), 🌐 **Ferrum Translate**, 🍪 **Cookie Auto-Dismiss**, 🌙 **Dark Reader Universel**, 🎬 **Contrôleur Vidéo & PiP+**.
- **🎨 Interface Premium & Installateur Windows Autonome**
  - Onglets détachables et réorganisables avec animation fluide, barre de favoris intelligente avec glisser-déposer et dossier automatique `Plus (N)`, **Navigation Privée Mode Minuit**, **Inspecteur intégré sur la même page (`F12`)**, menu clic droit Shadow DOM, Mode Lecture, QR Code, et Notes Rapides.
  - **Importateur 1 clic** depuis Chrome (`AccountBookmarks` + `Bookmarks`), Edge, Brave, Opera, Opera GX et Vivaldi.
  - **Installateur graphique autonome `Ferrum-Setup.exe`** qui installe Ferrum proprement sur Windows (raccourcis Bureau, Menu Démarrer, Programmes & Désinstallation).

---

## ⌨️ Raccourcis Clavier

| Raccourci | Action |
| :--- | :--- |
| `Ctrl + T` | Nouvel onglet Google (saisie immédiate) |
| `Ctrl + N` / `Ctrl + Maj + N` | Nouvelle fenêtre / Fenêtre Privée (Mode Minuit) |
| `Alt + D` (ou glisser vers le bas) | Détacher l'onglet dans une nouvelle fenêtre |
| `Ctrl + W` / `Ctrl + Maj + T` | Fermer / Rouvrir le dernier onglet fermé |
| `Ctrl + Maj + A` | Rechercher dans les onglets ouverts et fermés |
| `Ctrl + L` | Focus sur la barre de recherche Google |
| `Ctrl + D` / `Ctrl + Maj + B` | Ajouter aux favoris / Afficher la barre de favoris |
| `Alt + T` | Traduire la page en français (instantané) |
| `Alt + P` | Ouvrir le coffre-fort Mots de passe |
| `Alt + Maj + R` | Mode Lecture / Focus |
| `Ctrl + F` / `F11` | Rechercher dans la page / Plein écran |
| `Ctrl + H` / `Ctrl + J` | Historique / Téléchargements |
| `Ctrl + Maj + Suppr` | Effacer les données de navigation |
| `Ctrl +` / `Ctrl -` / `Ctrl 0` | Zoom +, Zoom −, Réinitialiser 100% |
| `F12` | Inspecteur intégré directement sur la page |

---

## 🏗️ Architecture du Projet

```text
ferrum-browser/
├── Cargo.toml                 # Dépendances Rust (tao, wry, aes-gcm, pbkdf2, ureq, rfd...)
├── build.rs                   # Ressources Win32 (icône + VERSIONINFO Sil-FK) & WebView2Loader.dll
├── ferrum.rc                  # Métadonnées Windows officielles (Ferrum / Sil-FK)
├── assets/                    # Logo officiel Ferrum (PNG + RGBA 32/48px)
├── src/
│   ├── main.rs                # Fenêtre frameless, moteur multi-onglets, Mode Jeu & Multi-Profils
│   ├── installer.rs           # Installateur graphique autonome Windows (Ferrum-Setup.exe)
│   ├── config.rs              # Préférences, thèmes & gestionnaire Multi-Profils Google
│   ├── google_search.rs       # Omnibox 100% Google + Suggest live
│   ├── vault.rs               # Coffre-fort AES-256-GCM + DPAPI + PBKDF2-250k + CSV
│   ├── translate.rs           # Moteur de traduction streaming multi-fournisseurs (Schannel TLS)
│   ├── importer.rs            # Import 1 clic Chrome/Edge/Brave/Opera/Vivaldi (AccountBookmarks + SQLite)
│   ├── storage.rs             # Favoris, historique, téléchargements, raccourcis, notes
│   ├── adblock.rs             # Moteur O(1) anti-pubs & trackers en Rust
│   ├── extensions.rs          # Gestionnaire Manifest V3 & téléchargeur CRX Chrome Web Store
│   ├── native_ext.rs          # Intégration native WebView2 ICoreWebView2Profile7
│   └── inject.rs              # Scripts injectés (traducteur, inspecteur, autofill, menu clic droit)
└── ui/
    ├── chrome.html            # Shell Ferrum (onglets, omnibox, barre favoris, panneau latéral)
    ├── chrome.css             # Design Material You & 4 thèmes (Clair, Sombre, Minuit, Océan)
    ├── chrome.js              # Logique réactive UI & pages ferrum://*
    └── installer.html         # Interface graphique de l'installateur Ferrum-Setup.exe
```

---

## 🚀 Compilation & Lancement (Windows)

### Prérequis
- **Windows 10 / 11** (Microsoft Edge WebView2 Runtime préinstallé)
- **Rust** (`rustup` — toolchain `x86_64-pc-windows-msvc` ou `x86_64-pc-windows-gnu` + MinGW-w64)

### 1. Compiler le navigateur `Ferrum`
```powershell
git clone https://github.com/Sil-FK/ferrum.git
cd ferrum
cargo build --release --bin ferrum-browser
```
L'exécutable optimisé est généré dans `target/release/ferrum-browser.exe`.

### 2. Compiler l'installateur graphique autonome `Ferrum-Setup.exe`
```powershell
cargo build --release --bin Ferrum-Installer-UI --features installer
Compress-Archive -Path target\release\Ferrum-Installer-UI.exe,target\release\WebView2Loader.dll -DestinationPath target\release\ferrum-setup-payload.zip -Force
cargo build --release --bin Ferrum-Setup --features bootstrap
```
L'installateur autonome (embarquant `ferrum-browser.exe`, `WebView2Loader.dll`, le mode `--silent-update` et l'icône officielle) est généré dans `target/release/Ferrum-Setup.exe`.

---

## 🔐 Confidentialité & Sécurité

- **Tes données restent 100% sur ton ordinateur** (`%APPDATA%\FerrumBrowser\` et `%LOCALAPPDATA%\FerrumBrowser\`).
- Les mots de passe sont chiffrés avec **AES-256-GCM + Windows DPAPI**, et peuvent être verrouillés par **Mot de passe Maître PBKDF2-HMAC-SHA256 (250 000 tours)** sans aucune clé sur le disque.
- Le fichier `.gitignore` exclut automatiquement toute base locale, clé de chiffrement ou export CSV afin de partager le projet sur GitHub en toute sécurité.

---

## 📄 Licence

Distribué sous licence **MIT** — © **Sil-FK**. Voir [`LICENSE`](LICENSE) pour plus d'informations.
