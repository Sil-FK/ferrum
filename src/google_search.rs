use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmniboxSuggestion {
    pub kind: String, // "google", "history", "bookmark", "url", "internal"
    pub text: String,
    pub url: String,
    pub subtitle: String,
}

/// Converts any user input from the Chrome Omnibox into either:
/// - an internal `ferrum://` page,
/// - a direct `https://` / `http://` URL if the input looks like a URL or domain,
/// - or exclusively a Google Search URL (`https://www.google.com/search?q=...`).
pub fn resolve_omnibox_input(input: &str, lang: &str, safe_search: bool) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "ferrum://newtab".to_string();
    }

    // Internal Ferrum pages (also support chrome:// aliases for familiarity!)
    let lower = trimmed.to_lowercase();
    if lower.starts_with("ferrum://") {
        return lower;
    }
    if let Some(rest) = lower.strip_prefix("chrome://") {
        return format!("ferrum://{}", rest);
    }

    // Explicit scheme
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("chrome-extension://")
        || lower.starts_with("extension://")
        || lower.starts_with("file://")
        || lower.starts_with("about:")
    {
        return trimmed.to_string();
    }

    // Localhost / IPv4 with optional port
    if !trimmed.contains(' ')
        && (lower.starts_with("localhost")
            || lower.starts_with("127.0.0.1")
            || lower.starts_with("0.0.0.0")
            || lower.starts_with("192.168.")
            || lower.starts_with("10."))
    {
        return format!("http://{}", trimmed);
    }

    // Domain-like heuristic: no spaces, contains a dot, valid TLD (at least 2 alpha chars)
    if !trimmed.contains(' ') && trimmed.contains('.') {
        let host_part = trimmed.split('/').next().unwrap_or("");
        let host_no_port = host_part.split(':').next().unwrap_or("");
        if let Some(tld) = host_no_port.rsplit('.').next() {
            let valid_tld = tld.len() >= 2
                && tld.len() <= 24
                && tld.chars().all(|c| c.is_ascii_alphabetic());
            let valid_host = !host_no_port.starts_with('.')
                && !host_no_port.ends_with('.')
                && host_no_port
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
            if valid_tld && valid_host {
                let candidate = format!("https://{}", trimmed);
                if Url::parse(&candidate).is_ok() {
                    return candidate;
                }
            }
        }
    }

    // Everything else goes 100% to Google Search!
    build_google_search_url(trimmed, lang, safe_search)
}

/// Builds a Google Search URL exclusively.
pub fn build_google_search_url(query: &str, lang: &str, safe_search: bool) -> String {
    let mut url = Url::parse("https://www.google.com/search").unwrap();
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("q", query);
        if !lang.is_empty() {
            pairs.append_pair("hl", lang);
        }
        if safe_search {
            pairs.append_pair("safe", "active");
        }
    }
    url.to_string()
}

/// Fetches live Google Search Autocomplete suggestions in pure Rust via `ureq`.
pub fn fetch_google_suggestions(query: &str, lang: &str) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.len() > 160 {
        return Vec::new();
    }

    let mut url = match Url::parse("https://suggestqueries.google.com/complete/search") {
        Ok(u) => u,
        Err(_) => return Vec::new(),
    };
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("client", "chrome");
        pairs.append_pair("hl", if lang.is_empty() { "fr" } else { lang });
        pairs.append_pair("q", trimmed);
    }

    let mut builder =
        ureq::AgentBuilder::new().timeout(std::time::Duration::from_millis(1800));
    if let Ok(connector) = native_tls::TlsConnector::new() {
        builder = builder.tls_connector(std::sync::Arc::new(connector));
    }
    let agent = builder.build();

    let resp = match agent
        .get(url.as_str())
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .call()
    {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };

    let Ok(json) = resp.into_json::<serde_json::Value>() else {
        return Vec::new();
    };

    // Format returned by Google Chrome suggest endpoint: [query, [sug1, sug2, ...], ...]
    json.get(1)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(|s| s.to_string()))
                .take(6)
                .collect()
        })
        .unwrap_or_default()
}

/// Extracts a clean display domain from a URL (e.g. "https://www.github.com/login" -> "github.com").
pub fn extract_domain(raw_url: &str) -> String {
    if let Ok(u) = Url::parse(raw_url) {
        if let Some(host) = u.host_str() {
            let h = host.to_lowercase();
            return h.strip_prefix("www.").unwrap_or(&h).to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_only_search_resolution() {
        let q = resolve_omnibox_input("rust programming language", "fr", false);
        assert!(q.starts_with("https://www.google.com/search?"));
        assert!(q.contains("q=rust+programming+language"));
        assert!(q.contains("hl=fr"));

        let safe = resolve_omnibox_input("chats mignons", "fr", true);
        assert!(safe.contains("safe=active"));
    }

    #[test]
    fn test_direct_urls_and_internal_pages() {
        assert_eq!(
            resolve_omnibox_input("github.com/rust-lang", "fr", false),
            "https://github.com/rust-lang"
        );
        assert_eq!(
            resolve_omnibox_input("localhost:3000", "fr", false),
            "http://localhost:3000"
        );
        assert_eq!(
            resolve_omnibox_input("chrome://settings", "fr", false),
            "ferrum://settings"
        );
        assert_eq!(
            extract_domain("https://www.YouTube.com/watch?v=123"),
            "youtube.com"
        );
    }
}
