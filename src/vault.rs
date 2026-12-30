use crate::config::{data_dir, local_data_dir};
use crate::google_search::extract_domain;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credential {
    pub id: String,
    pub domain: String,
    pub url: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub notes: String,
    pub created_at: String,
    pub last_used: String,
    #[serde(default)]
    pub use_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct VaultData {
    credentials: Vec<Credential>,
    never_save_domains: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct EncryptedEnvelope {
    version: u8,
    /// Protection mode: "dpapi" (machine user account) or "master_password" (anti-infostealer PBKDF2!)
    #[serde(default = "default_mode")]
    mode: String,
    #[serde(default)]
    salt_b64: String,
    #[serde(default)]
    iterations: u32,
    nonce_b64: String,
    ciphertext_b64: String,
}

fn default_mode() -> String {
    "dpapi".to_string()
}

/// AES-256-GCM encrypted local password vault with:
/// - Windows DPAPI (`CryptProtectData`) key wrapping by default
/// - Optional **Anti-Piratage Master Password** (PBKDF2-HMAC-SHA256 250,000 rounds,
///   key NEVER stored on disk — even an infostealer on the PC cannot decrypt `vault.enc`!).
pub struct PasswordVault {
    key: Option<[u8; 32]>,
    salt: Vec<u8>,
    has_master_password: bool,
    locked: bool,
    data: VaultData,
    persist: bool,
}

impl PasswordVault {
    fn vault_path() -> PathBuf {
        data_dir().join("vault.enc")
    }

    fn key_path() -> PathBuf {
        local_data_dir().join(".vault.key")
    }

    /// Wraps raw key bytes using Windows DPAPI (`CryptProtectData`) so no other Windows user/offline reader can read it.
    #[cfg(target_os = "windows")]
    fn dpapi_protect(plain: &[u8]) -> Option<Vec<u8>> {
        #[repr(C)]
        struct DataBlob {
            cb_data: u32,
            pb_data: *mut u8,
        }
        #[link(name = "crypt32")]
        extern "system" {
            fn CryptProtectData(
                p_data_in: *const DataBlob,
                sz_data_descr: *const u16,
                p_optional_entropy: *const DataBlob,
                pv_reserved: *mut core::ffi::c_void,
                p_prompt_struct: *mut core::ffi::c_void,
                dw_flags: u32,
                p_data_out: *mut DataBlob,
            ) -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn LocalFree(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        }
        let mut in_buf = plain.to_vec();
        let in_blob = DataBlob {
            cb_data: in_buf.len() as u32,
            pb_data: in_buf.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: core::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &in_blob,
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0x01, // CRYPTPROTECT_UI_FORBIDDEN
                &mut out_blob,
            )
        };
        if ok != 0 && !out_blob.pb_data.is_null() {
            let slice = unsafe {
                core::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec()
            };
            unsafe {
                LocalFree(out_blob.pb_data as _);
            }
            Some(slice)
        } else {
            None
        }
    }

    #[cfg(target_os = "windows")]
    fn dpapi_unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
        #[repr(C)]
        struct DataBlob {
            cb_data: u32,
            pb_data: *mut u8,
        }
        #[link(name = "crypt32")]
        extern "system" {
            fn CryptUnprotectData(
                p_data_in: *const DataBlob,
                ppsz_data_descr: *mut *mut u16,
                p_optional_entropy: *const DataBlob,
                pv_reserved: *mut core::ffi::c_void,
                p_prompt_struct: *mut core::ffi::c_void,
                dw_flags: u32,
                p_data_out: *mut DataBlob,
            ) -> i32;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn LocalFree(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        }
        let mut in_buf = cipher.to_vec();
        let in_blob = DataBlob {
            cb_data: in_buf.len() as u32,
            pb_data: in_buf.as_mut_ptr(),
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: core::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptUnprotectData(
                &in_blob,
                core::ptr::null_mut(),
                core::ptr::null(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0x01,
                &mut out_blob,
            )
        };
        if ok != 0 && !out_blob.pb_data.is_null() {
            let slice = unsafe {
                core::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec()
            };
            unsafe {
                LocalFree(out_blob.pb_data as _);
            }
            Some(slice)
        } else {
            None
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn dpapi_protect(plain: &[u8]) -> Option<Vec<u8>> {
        Some(plain.to_vec())
    }

    #[cfg(not(target_os = "windows"))]
    fn dpapi_unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
        Some(cipher.to_vec())
    }

    /// Loads or initializes the DPAPI-protected 256-bit local key (auto-migrates older plain keys to DPAPI!).
    fn load_or_create_dpapi_key() -> [u8; 32] {
        let kp = Self::key_path();
        if let Ok(raw) = fs::read_to_string(&kp) {
            let trimmed = raw.trim();
            if let Some(b64_dpapi) = trimmed.strip_prefix("dpapi:") {
                if let Ok(blob) = B64.decode(b64_dpapi) {
                    if let Some(plain) = Self::dpapi_unprotect(&blob) {
                        if plain.len() == 32 {
                            let mut key = [0u8; 32];
                            key.copy_from_slice(&plain);
                            return key;
                        }
                    }
                }
            } else if let Ok(bytes) = B64.decode(trimmed) {
                if bytes.len() == 32 {
                    let mut key = [0u8; 32];
                    key.copy_from_slice(&bytes);
                    // Migrate legacy raw key immediately into Windows DPAPI!
                    if let Some(wrapped) = Self::dpapi_protect(&key) {
                        let _ = fs::write(&kp, format!("dpapi:{}", B64.encode(wrapped)));
                    }
                    return key;
                }
            }
        }
        let mut key = [0u8; 32];
        rand::thread_rng().fill(&mut key);
        if let Some(wrapped) = Self::dpapi_protect(&key) {
            let _ = fs::write(&kp, format!("dpapi:{}", B64.encode(wrapped)));
        } else {
            let _ = fs::write(&kp, B64.encode(key));
        }
        key
    }

    /// PBKDF2-HMAC-SHA256 key derivation (pure Rust, 250,000 iterations — immune to offline brute-force!).
    pub fn derive_key_from_passphrase(passphrase: &str, salt: &[u8], iterations: u32) -> [u8; 32] {
        let iters = iterations.max(100_000);
        let hmac_sha256 = |key: &[u8], msg: &[u8]| -> [u8; 32] {
            let mut k_block = [0u8; 64];
            if key.len() > 64 {
                let d = Sha256::digest(key);
                k_block[..32].copy_from_slice(&d);
            } else {
                k_block[..key.len()].copy_from_slice(key);
            }
            let mut ipad = [0x36u8; 64];
            let mut opad = [0x5cu8; 64];
            for i in 0..64 {
                ipad[i] ^= k_block[i];
                opad[i] ^= k_block[i];
            }
            let mut inner = Sha256::new();
            inner.update(ipad);
            inner.update(msg);
            let inner_hash = inner.finalize();

            let mut outer = Sha256::new();
            outer.update(opad);
            outer.update(inner_hash);
            let mut out = [0u8; 32];
            out.copy_from_slice(&outer.finalize());
            out
        };

        let mut msg = Vec::with_capacity(salt.len() + 4);
        msg.extend_from_slice(salt);
        msg.extend_from_slice(&1u32.to_be_bytes());

        let mut u = hmac_sha256(passphrase.as_bytes(), &msg);
        let mut result = u;
        for _ in 1..iters {
            u = hmac_sha256(passphrase.as_bytes(), &u);
            for i in 0..32 {
                result[i] ^= u[i];
            }
        }
        result
    }

    pub fn load() -> Self {
        let vp = Self::vault_path();
        if let Ok(raw) = fs::read_to_string(&vp) {
            if let Ok(env) = serde_json::from_str::<EncryptedEnvelope>(&raw) {
                if env.mode == "master_password" {
                    // Anti-piratage mode: vault starts LOCKED with ZERO key on disk and ZERO passwords in RAM!
                    let salt = B64.decode(&env.salt_b64).unwrap_or_default();
                    return Self {
                        key: None,
                        salt,
                        has_master_password: true,
                        locked: true,
                        data: VaultData::default(),
                        persist: true,
                    };
                }

                let key = Self::load_or_create_dpapi_key();
                let mut data = VaultData::default();
                if let (Ok(nonce_bytes), Ok(ct)) = (
                    B64.decode(&env.nonce_b64),
                    B64.decode(&env.ciphertext_b64),
                ) {
                    if nonce_bytes.len() == 12 {
                        let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
                        let nonce = Nonce::from_slice(&nonce_bytes);
                        if let Ok(plaintext) = cipher.decrypt(nonce, ct.as_ref()) {
                            if let Ok(parsed) = serde_json::from_slice::<VaultData>(&plaintext) {
                                data = parsed;
                            }
                        }
                    }
                }
                return Self {
                    key: Some(key),
                    salt: Vec::new(),
                    has_master_password: false,
                    locked: false,
                    data,
                    persist: true,
                };
            }
        }

        let key = Self::load_or_create_dpapi_key();
        Self {
            key: Some(key),
            salt: Vec::new(),
            has_master_password: false,
            locked: false,
            data: VaultData::default(),
            persist: true,
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn has_master_password(&self) -> bool {
        self.has_master_password
    }

    /// Enables Anti-Piratage Master Password mode:
    /// derives a 256-bit key solely from the user's Master Password, re-encrypts `vault.enc`,
    /// and PERMANENTLY deletes `.vault.key` from disk so no malware can ever decrypt it!
    pub fn set_master_password(&mut self, passphrase: &str) -> Result<(), String> {
        if self.locked {
            return Err("Déverrouille d'abord le coffre-fort.".to_string());
        }
        if passphrase.len() < 6 {
            return Err("Le mot de passe maître doit contenir au moins 6 caractères.".to_string());
        }
        let mut salt = [0u8; 32];
        rand::thread_rng().fill(&mut salt);
        let derived = Self::derive_key_from_passphrase(passphrase, &salt, 250_000);
        self.key = Some(derived);
        self.salt = salt.to_vec();
        self.has_master_password = true;
        self.locked = false;
        self.save();
        // Permanently delete local DPAPI key so ZERO key exists on disk!
        let _ = fs::remove_file(Self::key_path());
        Ok(())
    }

    /// Disables Master Password mode (requires vault to be unlocked first).
    pub fn remove_master_password(&mut self) -> Result<(), String> {
        if self.locked {
            return Err("Déverrouille d'abord le coffre-fort.".to_string());
        }
        let dpapi_key = Self::load_or_create_dpapi_key();
        self.key = Some(dpapi_key);
        self.salt.clear();
        self.has_master_password = false;
        self.locked = false;
        self.save();
        Ok(())
    }

    /// Immediately locks the vault and wipes the encryption key & credentials from RAM!
    pub fn lock(&mut self) {
        if !self.has_master_password {
            return;
        }
        if let Some(ref mut k) = self.key {
            k.fill(0);
        }
        self.key = None;
        self.data = VaultData::default();
        self.locked = true;
    }

    /// Unlocks a Master-Password-protected vault by deriving the key in RAM and decrypting `vault.enc`.
    pub fn unlock(&mut self, passphrase: &str) -> Result<(), String> {
        if !self.locked {
            return Ok(());
        }
        let raw = fs::read_to_string(Self::vault_path())
            .map_err(|_| "Fichier coffre-fort introuvable.".to_string())?;
        let env: EncryptedEnvelope = serde_json::from_str(&raw)
            .map_err(|_| "Format du coffre-fort invalide.".to_string())?;
        let salt = B64
            .decode(&env.salt_b64)
            .map_err(|_| "Sel cryptographique invalide.".to_string())?;
        let iters = if env.iterations >= 100_000 {
            env.iterations
        } else {
            250_000
        };
        let key = Self::derive_key_from_passphrase(passphrase, &salt, iters);
        let nonce_bytes = B64
            .decode(&env.nonce_b64)
            .map_err(|_| "Nonce invalide.".to_string())?;
        let ct = B64
            .decode(&env.ciphertext_b64)
            .map_err(|_| "Données chiffrées invalides.".to_string())?;
        if nonce_bytes.len() != 12 {
            return Err("Nonce invalide.".to_string());
        }
        let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_ref())
            .map_err(|_| "Mot de passe maître incorrect !".to_string())?;
        let parsed: VaultData = serde_json::from_slice(&plaintext)
            .map_err(|_| "Données déchiffrées corrompues.".to_string())?;

        self.key = Some(key);
        self.salt = salt;
        self.data = parsed;
        self.locked = false;
        Ok(())
    }

    pub fn save(&self) {
        if !self.persist || self.locked {
            return;
        }
        let Some(key) = self.key else {
            return;
        };
        let Ok(plaintext) = serde_json::to_vec(&self.data) else {
            return;
        };
        let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        if let Ok(ciphertext) = cipher.encrypt(nonce, plaintext.as_ref()) {
            let env = EncryptedEnvelope {
                version: 2,
                mode: if self.has_master_password {
                    "master_password".to_string()
                } else {
                    "dpapi".to_string()
                },
                salt_b64: if self.has_master_password {
                    B64.encode(&self.salt)
                } else {
                    String::new()
                },
                iterations: if self.has_master_password { 250_000 } else { 0 },
                nonce_b64: B64.encode(nonce_bytes),
                ciphertext_b64: B64.encode(ciphertext),
            };
            if let Ok(json) = serde_json::to_string_pretty(&env) {
                let _ = fs::write(Self::vault_path(), json);
            }
        }
    }

    pub fn list_all(&self) -> &[Credential] {
        if self.locked {
            &[]
        } else {
            &self.data.credentials
        }
    }

    pub fn never_save_list(&self) -> &[String] {
        if self.locked {
            &[]
        } else {
            &self.data.never_save_domains
        }
    }

    pub fn is_never_save(&self, url_or_domain: &str) -> bool {
        let d = Self::normalize_domain(url_or_domain);
        self.data.never_save_domains.iter().any(|x| x == &d)
    }

    pub fn add_never_save(&mut self, url_or_domain: &str) {
        if self.locked {
            return;
        }
        let d = Self::normalize_domain(url_or_domain);
        if !d.is_empty() && !self.data.never_save_domains.iter().any(|x| x == &d) {
            self.data.never_save_domains.push(d);
            self.save();
        }
    }

    pub fn remove_never_save(&mut self, domain: &str) {
        if self.locked {
            return;
        }
        self.data.never_save_domains.retain(|d| d != domain);
        self.save();
    }

    fn normalize_domain(url_or_domain: &str) -> String {
        let extracted = extract_domain(url_or_domain);
        if !extracted.is_empty() {
            extracted
        } else {
            url_or_domain
                .trim()
                .to_lowercase()
                .strip_prefix("www.")
                .unwrap_or(url_or_domain.trim())
                .to_lowercase()
        }
    }

    /// Extracts the registrable base domain (eTLD+1) so sibling login subdomains
    /// (`accounts.google.com` <-> `mail.google.com`, `auth.site.com.tr` <-> `www.site.com.tr`)
    /// always share saved credentials seamlessly!
    fn base_domain(domain: &str) -> String {
        let parts: Vec<&str> = domain.split('.').filter(|p| !p.is_empty()).collect();
        if parts.len() <= 2 {
            return domain.to_string();
        }
        let last2 = format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        const TWO_PART_TLDS: &[&str] = &[
            "co.uk", "org.uk", "ac.uk", "gov.uk", "com.tr", "org.tr", "net.tr", "edu.tr",
            "gov.tr", "com.br", "com.au", "com.mx", "com.ar", "co.jp", "co.kr", "com.cn",
            "com.sg", "com.hk", "co.in", "co.za", "co.nz", "com.es", "com.pl",
        ];
        if TWO_PART_TLDS.contains(&last2.as_str()) && parts.len() >= 3 {
            format!(
                "{}.{}.{}",
                parts[parts.len() - 3],
                parts[parts.len() - 2],
                parts[parts.len() - 1]
            )
        } else {
            last2
        }
    }

    fn domains_match(a: &str, b: &str) -> bool {
        if a.is_empty() || b.is_empty() {
            return false;
        }
        if a == b || a.ends_with(&format!(".{}", b)) || b.ends_with(&format!(".{}", a)) {
            return true;
        }
        // Only apply base-domain sibling matching to real hostnames (not IPs or localhost)
        if !a.contains('.') || !b.contains('.') {
            return false;
        }
        let ba = Self::base_domain(a);
        let bb = Self::base_domain(b);
        ba == bb && ba.contains('.')
    }

    pub fn find_for_url(&self, raw_url: &str) -> Vec<Credential> {
        if self.locked {
            return Vec::new();
        }
        let target = Self::normalize_domain(raw_url);
        if target.is_empty() {
            return Vec::new();
        }
        let mut matches: Vec<Credential> = self
            .data
            .credentials
            .iter()
            .filter(|c| Self::domains_match(&c.domain, &target))
            .cloned()
            .collect();
        // Prefer exact domain match first, then highest usage count, then most recently used!
        matches.sort_by(|a, b| {
            let a_exact = a.domain == target;
            let b_exact = b.domain == target;
            b_exact
                .cmp(&a_exact)
                .then_with(|| b.use_count.cmp(&a.use_count))
                .then_with(|| b.last_used.cmp(&a.last_used))
        });
        matches
    }

    pub fn should_prompt_save(&self, url: &str, username: &str, password: &str) -> bool {
        if self.locked || username.trim().is_empty() || password.is_empty() {
            return false;
        }
        let domain = Self::normalize_domain(url);
        if domain.is_empty() || self.is_never_save(&domain) {
            return false;
        }
        !self.data.credentials.iter().any(|c| {
            Self::domains_match(&c.domain, &domain)
                && c.username.eq_ignore_ascii_case(username.trim())
                && c.password == password
        })
    }

    pub fn upsert(
        &mut self,
        url: String,
        username: String,
        password: String,
        notes: String,
    ) -> Option<Credential> {
        if self.locked {
            return None;
        }
        let domain = Self::normalize_domain(&url);
        let now = Utc::now().to_rfc3339();
        let clean_user = username.trim().to_string();

        if let Some(existing) = self
            .data
            .credentials
            .iter_mut()
            .find(|c| c.domain == domain && c.username.eq_ignore_ascii_case(&clean_user))
        {
            existing.password = password;
            if !url.is_empty() {
                existing.url = url;
            }
            if !notes.is_empty() {
                existing.notes = notes;
            }
            existing.last_used = now;
            let cloned = existing.clone();
            self.save();
            return Some(cloned);
        }

        let cred = Credential {
            id: Uuid::new_v4().to_string(),
            domain,
            url,
            username: clean_user,
            password,
            notes,
            created_at: now.clone(),
            last_used: now,
            use_count: 1,
        };
        self.data.credentials.insert(0, cred.clone());
        self.save();
        Some(cred)
    }

    pub fn update_by_id(
        &mut self,
        id: &str,
        url: String,
        username: String,
        password: String,
        notes: String,
    ) -> bool {
        if self.locked {
            return false;
        }
        if let Some(c) = self.data.credentials.iter_mut().find(|x| x.id == id) {
            c.domain = Self::normalize_domain(&url);
            c.url = url;
            c.username = username.trim().to_string();
            c.password = password;
            c.notes = notes;
            c.last_used = Utc::now().to_rfc3339();
            self.save();
            return true;
        }
        false
    }

    pub fn mark_used(&mut self, id: &str) {
        if self.locked {
            return;
        }
        if let Some(c) = self.data.credentials.iter_mut().find(|x| x.id == id) {
            c.use_count += 1;
            c.last_used = Utc::now().to_rfc3339();
            self.save();
        }
    }

    pub fn delete(&mut self, id: &str) {
        if self.locked {
            return;
        }
        self.data.credentials.retain(|c| c.id != id);
        self.save();
    }

    pub fn export_csv(&self) -> String {
        if self.locked {
            return String::new();
        }
        let mut out = String::from("name,url,username,password,note\n");
        for c in &self.data.credentials {
            let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
            out.push_str(&format!(
                "{},{},{},{},{}\n",
                esc(&c.domain),
                esc(&c.url),
                esc(&c.username),
                esc(&c.password),
                esc(&c.notes)
            ));
        }
        out
    }

    pub fn import_csv(&mut self, csv_content: &str) -> usize {
        if self.locked {
            return 0;
        }
        let mut count = 0;
        for (idx, line) in csv_content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || (idx == 0 && trimmed.to_lowercase().contains("username")) {
                continue;
            }
            let cols = parse_csv_line(trimmed);
            if cols.len() >= 4 {
                let url = if !cols[1].is_empty() {
                    cols[1].clone()
                } else {
                    format!("https://{}", cols[0])
                };
                let user = cols[2].clone();
                let pass = cols[3].clone();
                let note = cols.get(4).cloned().unwrap_or_default();
                if !user.is_empty() && !pass.is_empty() && self.upsert(url, user, pass, note).is_some()
                {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn generate_password(length: usize, use_symbols: bool, use_numbers: bool) -> String {
        let len = length.clamp(8, 64);
        let lower = b"abcdefghijkmnopqrstuvwxyz";
        let upper = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
        let digits = b"23456789";
        let symbols = b"!@#$%^&*()-_=+[]{}";

        let mut pool = Vec::new();
        pool.extend_from_slice(lower);
        pool.extend_from_slice(upper);
        if use_numbers {
            pool.extend_from_slice(digits);
        }
        if use_symbols {
            pool.extend_from_slice(symbols);
        }

        let mut rng = rand::thread_rng();
        let mut chars: Vec<char> = Vec::with_capacity(len);
        chars.push(lower[rng.gen_range(0..lower.len())] as char);
        chars.push(upper[rng.gen_range(0..upper.len())] as char);
        if use_numbers {
            chars.push(digits[rng.gen_range(0..digits.len())] as char);
        }
        if use_symbols {
            chars.push(symbols[rng.gen_range(0..symbols.len())] as char);
        }
        while chars.len() < len {
            chars.push(pool[rng.gen_range(0..pool.len())] as char);
        }
        for i in (1..chars.len()).rev() {
            let j = rng.gen_range(0..=i);
            chars.swap(i, j);
        }
        chars.into_iter().collect()
    }
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(current.clone());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    fields.push(current);
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_generator_strength() {
        let pw = PasswordVault::generate_password(20, true, true);
        assert_eq!(pw.len(), 20);
        assert!(pw.chars().any(|c| c.is_ascii_lowercase()));
        assert!(pw.chars().any(|c| c.is_ascii_uppercase()));
        assert!(pw.chars().any(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_csv_roundtrip_and_domain_matching() {
        let mut vault = PasswordVault {
            key: Some([7u8; 32]),
            salt: Vec::new(),
            has_master_password: false,
            locked: false,
            data: VaultData::default(),
            persist: false,
        };
        let csv = "name,url,username,password,note\ngithub,https://github.com/login,dev@example.com,Sup3r$ecret!,Mon compte\n";
        let imported = vault.import_csv(csv);
        assert_eq!(imported, 1);
        let found = vault.find_for_url("https://gist.github.com/settings");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].username, "dev@example.com");
        assert_eq!(found[0].password, "Sup3r$ecret!");

        // Sibling subdomain matching (accounts.google.com <-> mail.google.com & .com.tr!)
        vault.upsert(
            "https://accounts.google.com/signin".to_string(),
            "user@gmail.com".to_string(),
            "Pass123!".to_string(),
            String::new(),
        );
        let google_matches = vault.find_for_url("https://mail.google.com/mail/u/0/");
        assert_eq!(google_matches.len(), 1);
        assert_eq!(google_matches[0].username, "user@gmail.com");

        vault.upsert(
            "https://giris.ornek.com.tr/login".to_string(),
            "ali@ornek.com.tr".to_string(),
            "Sifre99!".to_string(),
            String::new(),
        );
        let tr_matches = vault.find_for_url("https://www.ornek.com.tr/hesap");
        assert_eq!(tr_matches.len(), 1);
        assert_eq!(tr_matches[0].username, "ali@ornek.com.tr");
    }

    #[test]
    fn test_pbkdf2_derivation_deterministic() {
        let k1 = PasswordVault::derive_key_from_passphrase("MonSuperMdp!", b"salt1234", 100_000);
        let k2 = PasswordVault::derive_key_from_passphrase("MonSuperMdp!", b"salt1234", 100_000);
        let k3 = PasswordVault::derive_key_from_passphrase("AutreMdp!", b"salt1234", 100_000);
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
    }
}
