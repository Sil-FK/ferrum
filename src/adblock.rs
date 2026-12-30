use std::collections::HashSet;
use url::Url;

/// Ultra-fast O(1) Rust ad & tracker blocker engine.
pub struct AdBlocker {
    blocked_domains: HashSet<&'static str>,
    blocked_domains_js: String,
}

impl AdBlocker {
    pub fn new() -> Self {
        let domains = [
            "doubleclick.net",
            "googlesyndication.com",
            "googleadservices.com",
            "google-analytics.com",
            "googletagmanager.com",
            "googletagservices.com",
            "adservice.google.com",
            "pagead2.googlesyndication.com",
            "ads.youtube.com",
            "adnxs.com",
            "adsrvr.org",
            "adform.net",
            "adroll.com",
            "amazon-adsystem.com",
            "taboola.com",
            "outbrain.com",
            "criteo.com",
            "criteo.net",
            "pubmatic.com",
            "rubiconproject.com",
            "openx.net",
            "casalemedia.com",
            "quantserve.com",
            "scorecardresearch.com",
            "hotjar.com",
            "fullstory.com",
            "mixpanel.com",
            "segment.io",
            "amplitude.com",
            "omtrdc.net",
            "demdex.net",
            "krxd.net",
            "bluekai.com",
            "rlcdn.com",
            "tapad.com",
            "bidswitch.net",
            "smartadserver.com",
            "teads.tv",
            "zedo.com",
            "popads.net",
            "popcash.net",
            "propellerads.com",
            "exoclick.com",
            "mgid.com",
            "revcontent.com",
            "sharethrough.com",
            "triplelift.com",
            "indexww.com",
            "33across.com",
            "yieldmo.com",
            "advertising.com",
            "moatads.com",
            "doubleverify.com",
            "adsafeprotected.com",
            "chartbeat.com",
            "newrelic.com",
            "nr-data.net",
            "clarity.ms",
            "bat.bing.com",
            "ads.twitter.com",
            "ads-twitter.com",
            "analytics.tiktok.com",
            "ads.tiktok.com",
            "pixel.facebook.com",
            "an.facebook.com",
            "connect.facebook.net",
        ];

        let mut sorted: Vec<&'static str> = domains.to_vec();
        sorted.sort_unstable();
        let blocked_domains_js =
            serde_json::to_string(&sorted).unwrap_or_else(|_| "[]".to_string());

        Self {
            blocked_domains: domains.into_iter().collect(),
            blocked_domains_js,
        }
    }

    /// Checks whether a URL belongs to a known ad/tracker domain or subdomain.
    pub fn should_block_url(&self, raw_url: &str) -> bool {
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let host_lower = host.to_lowercase();
        let parts: Vec<&str> = host_lower.split('.').collect();
        for i in 0..parts.len() {
            let candidate = parts[i..].join(".");
            if self.blocked_domains.contains(candidate.as_str()) {
                return true;
            }
        }
        false
    }

    /// Returns the pre-serialized JS array literal of blocked host substrings (0 allocations per tab!).
    pub fn blocked_domains_js_array(&self) -> &str {
        &self.blocked_domains_js
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adblock_domains() {
        let ab = AdBlocker::new();
        assert!(ab.should_block_url("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"));
        assert!(ab.should_block_url("https://stats.g.doubleclick.net/r/collect"));
        assert!(!ab.should_block_url("https://www.google.com/search?q=rust"));
        assert!(!ab.should_block_url("https://github.com"));
    }
}
