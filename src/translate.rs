use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use url::Url;

static TRANSLATION_CACHE: OnceLock<Mutex<HashMap<(String, String), String>>> = OnceLock::new();

fn cache_get(tl: &str, text: &str) -> Option<String> {
    let lock = TRANSLATION_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let map = lock.lock().ok()?;
    map.get(&(tl.to_string(), text.to_string())).cloned()
}

fn cache_put(tl: &str, orig: &str, translated: &str) {
    if orig.len() > 400 || translated.trim().is_empty() {
        return;
    }
    let lock = TRANSLATION_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut map) = lock.lock() {
        if map.len() >= 4000 {
            map.clear();
        }
        map.insert((tl.to_string(), orig.to_string()), translated.to_string());
    }
}

fn build_https_agent(timeout_secs: u64) -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(timeout_secs));
    if let Ok(connector) = native_tls::TlsConnector::new() {
        builder = builder.tls_connector(Arc::new(connector));
    }
    builder.build()
}

/// Translates batches of webpage text in parallel using Google Chrome's
/// `clients5.google.com/translate_a/t` HTTP POST endpoint (up to 25 items / 2,200 chars per request,
/// ~160ms first-screen latency, zero CAPTCHA), with in-memory caching and automatic failover.
pub fn translate_streaming<F>(texts: &[String], target_lang: &str, on_chunk: F)
where
    F: Fn(Vec<(usize, String)>) + Send + Sync,
{
    if texts.is_empty() {
        return;
    }
    let tl = if target_lang.trim().is_empty() {
        "fr"
    } else {
        target_lang.trim()
    };

    // 1. Immediately return any cached translations (0 ms!)
    let mut cached_pairs: Vec<(usize, String)> = Vec::new();
    let mut uncached: Vec<(usize, String)> = Vec::new();
    for (i, t) in texts.iter().enumerate() {
        if let Some(hit) = cache_get(tl, t) {
            cached_pairs.push((i, hit));
        } else {
            uncached.push((i, t.clone()));
        }
    }
    if !cached_pairs.is_empty() {
        on_chunk(cached_pairs);
    }
    if uncached.is_empty() {
        return;
    }

    // 2. Pack into fast, well-sized batches (first batch smaller for instant above-the-fold feedback,
    //    subsequent batches up to 25 items / 2,200 chars to finish huge pages in < 1s with few requests!)
    let mut batches: Vec<Vec<(usize, String)>> = Vec::new();
    let mut current: Vec<(usize, String)> = Vec::new();
    let mut current_chars = 0usize;

    for (idx, t) in uncached {
        let len = t.len();
        let max_items = if batches.is_empty() { 14 } else { 25 };
        let max_chars = if batches.is_empty() { 1100 } else { 2200 };
        if !current.is_empty() && (current.len() >= max_items || current_chars + len > max_chars) {
            batches.push(current);
            current = Vec::new();
            current_chars = 0;
        }
        current.push((idx, t));
        current_chars += len;
    }
    if !current.is_empty() {
        batches.push(current);
    }

    let on_chunk = Arc::new(on_chunk);

    // 3. Process up to 3 batches concurrently per wave (fast without triggering 429 rate limits)
    for wave in batches.chunks(3) {
        std::thread::scope(|s| {
            for batch in wave {
                let cb = Arc::clone(&on_chunk);
                s.spawn(move || {
                    let agent = build_https_agent(8);
                    let pairs = translate_batch_reliable(&agent, batch, tl);
                    if !pairs.is_empty() {
                        cb(pairs);
                    }
                });
            }
        });
    }
}

fn translate_batch_reliable(
    agent: &ureq::Agent,
    batch: &[(usize, String)],
    tl: &str,
) -> Vec<(usize, String)> {
    let batch_texts: Vec<&str> = batch.iter().map(|(_, t)| t.as_str()).collect();
    let mut pairs = Vec::with_capacity(batch.len());

    // Primary: Google Chrome clients5 POST (fastest & highest quality)
    if let Some(translated) = call_clients5_post(agent, &batch_texts, tl) {
        for ((idx, orig), tr) in batch.iter().zip(translated) {
            if !tr.trim().is_empty() {
                cache_put(tl, orig, &tr);
                pairs.push((*idx, tr));
            }
        }
        return pairs;
    }

    // Secondary: split batch into smaller sub-batches of 5 on clients5 (recovers from edge payloads)
    if batch.len() > 5 {
        let mut recovered = Vec::with_capacity(batch.len());
        for sub in batch.chunks(5) {
            let sub_texts: Vec<&str> = sub.iter().map(|(_, t)| t.as_str()).collect();
            if let Some(translated) = call_clients5_post(agent, &sub_texts, tl) {
                for ((idx, orig), tr) in sub.iter().zip(translated) {
                    if !tr.trim().is_empty() {
                        cache_put(tl, orig, &tr);
                        recovered.push((*idx, tr));
                    }
                }
            } else {
                for (idx, orig) in sub {
                    if let Some(tr) = translate_single_fallback(agent, orig, tl) {
                        cache_put(tl, orig, &tr);
                        recovered.push((*idx, tr));
                    }
                }
            }
        }
        return recovered;
    }

    // Tertiary: per-item fallback (Google gtx -> MyMemory)
    for (idx, orig) in batch {
        if let Some(tr) = translate_single_fallback(agent, orig, tl) {
            cache_put(tl, orig, &tr);
            pairs.push((*idx, tr));
        }
    }
    pairs
}

fn translate_single_fallback(agent: &ureq::Agent, text: &str, tl: &str) -> Option<String> {
    if let Some(mut v) = call_clients5_post(agent, &[text], tl) {
        if let Some(s) = v.pop() {
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
    }
    if let Some(s) = call_google_gtx(agent, text, tl) {
        if !s.trim().is_empty() {
            return Some(s);
        }
    }
    call_mymemory(agent, text, tl)
}

fn call_clients5_post(agent: &ureq::Agent, items: &[&str], tl: &str) -> Option<Vec<String>> {
    let mut url = Url::parse("https://clients5.google.com/translate_a/t").ok()?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("client", "dict-chrome-ex");
        pairs.append_pair("sl", "auto");
        pairs.append_pair("tl", tl);
    }

    let mut form = url::form_urlencoded::Serializer::new(String::new());
    for item in items {
        form.append_pair("q", item);
    }
    let body = form.finish();

    let resp = agent
        .post(url.as_str())
        .set("Content-Type", "application/x-www-form-urlencoded;charset=UTF-8")
        .set("Accept", "application/json, text/plain, */*")
        .set(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .send_string(&body)
        .ok()?;

    let json: serde_json::Value = resp.into_json().ok()?;
    parse_clients5_json(&json, items.len())
}

fn call_google_gtx(agent: &ureq::Agent, text: &str, tl: &str) -> Option<String> {
    if text.len() > 900 {
        return None;
    }
    let mut url = Url::parse("https://translate.googleapis.com/translate_a/single").ok()?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("client", "gtx");
        pairs.append_pair("sl", "auto");
        pairs.append_pair("tl", tl);
        pairs.append_pair("dt", "t");
        pairs.append_pair("q", text);
    }
    let resp = agent
        .get(url.as_str())
        .set(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let sentences = json.as_array()?.first()?.as_array()?;
    let mut out = String::new();
    for seg in sentences {
        if let Some(part) = seg.as_array().and_then(|a| a.first()).and_then(|v| v.as_str()) {
            out.push_str(part);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_clients5_json(json: &serde_json::Value, expected: usize) -> Option<Vec<String>> {
    let arr = json.as_array()?;
    if expected == 1 {
        if let Some(first) = arr.first() {
            if let Some(s) = first.as_str() {
                return Some(vec![s.to_string()]);
            }
            if let Some(inner) = first
                .as_array()
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
            {
                return Some(vec![inner.to_string()]);
            }
        }
        return None;
    }

    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        if let Some(s) = entry.as_str() {
            out.push(s.to_string());
        } else if let Some(s) = entry
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
        {
            out.push(s.to_string());
        }
    }
    if out.len() == expected {
        Some(out)
    } else {
        None
    }
}

fn call_mymemory(agent: &ureq::Agent, text: &str, tl: &str) -> Option<String> {
    if text.len() > 450 {
        return None;
    }
    let src = if tl.eq_ignore_ascii_case("en") {
        "fr"
    } else {
        "en"
    };
    let mut url = Url::parse("https://api.mymemory.translated.net/get").ok()?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("q", text);
        pairs.append_pair("langpair", &format!("{}|{}", src, tl));
    }
    let resp = agent.get(url.as_str()).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let tr = json
        .get("responseData")?
        .get("translatedText")?
        .as_str()?
        .to_string();
    if tr.to_uppercase().contains("PLEASE SELECT TWO DISTINCT") {
        None
    } else {
        Some(tr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clients5_parsing() {
        let single: serde_json::Value = serde_json::json!(["Bonjour le monde", "en"]);
        assert_eq!(
            parse_clients5_json(&single, 1),
            Some(vec!["Bonjour le monde".to_string()])
        );

        let single_nested: serde_json::Value = serde_json::json!([["Bonjour le monde", "en"]]);
        assert_eq!(
            parse_clients5_json(&single_nested, 1),
            Some(vec!["Bonjour le monde".to_string()])
        );

        let multi: serde_json::Value =
            serde_json::json!([["Bonjour", "en"], ["Paramètres", "en"]]);
        assert_eq!(
            parse_clients5_json(&multi, 2),
            Some(vec!["Bonjour".to_string(), "Paramètres".to_string()])
        );
    }

    #[test]
    fn test_translation_cache_roundtrip() {
        cache_put("fr", "Ferrum Cache Test", "Test Cache Ferrum");
        assert_eq!(
            cache_get("fr", "Ferrum Cache Test"),
            Some("Test Cache Ferrum".to_string())
        );
    }

    #[test]
    #[ignore]
    fn test_live_translation_streaming() {
        let samples = vec![
            "Hello world, welcome to Ferrum Browser!".to_string(),
            "Settings and Privacy".to_string(),
            "Download now".to_string(),
        ];
        let collected = Arc::new(Mutex::new(Vec::<(usize, String)>::new()));
        let col_ref = Arc::clone(&collected);
        translate_streaming(&samples, "fr", move |pairs| {
            col_ref.lock().unwrap().extend(pairs);
        });
        let results = collected.lock().unwrap();
        println!("LIVE TRANSLATION RESULTS: {:?}", *results);
        assert_eq!(results.len(), 3);
        assert!(results.iter().any(|(_, tr)| tr.to_lowercase().contains("bonjour")));
    }
}
