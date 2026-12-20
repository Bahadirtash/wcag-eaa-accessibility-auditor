mod guard;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const EVENT_NAME: &str = "wcag_page_audited";

fn sha256_hex(b: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b);
    h.finalize().iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn count_tags_missing_attr(html_low: &str, tag_open: &str, attr: &str) -> (usize, usize) {
    let mut total = 0usize;
    let mut missing = 0usize;
    let mut rest = html_low;
    while let Some(idx) = rest.find(tag_open) {
        let after = &rest[idx..];
        let end = after.find('>').unwrap_or(after.len());
        let tag_slice = &after[..end];
        total += 1;
        if !tag_slice.contains(attr) {
            missing += 1;
        }
        rest = &after[end.min(after.len())..];
        if !rest.is_empty() {
            rest = &rest[1..];
        }
    }
    (total, missing)
}

pub fn audit_html_wcag(url: &str, html: &str) -> Value {
    let low = html.to_ascii_lowercase();
    let has_html_lang = low.contains("<html") && low.contains("lang=");
    let has_title = low.contains("<title>") || low.contains("<title ");
    let has_h1 = low.contains("<h1");
    let has_main_landmark = low.contains("<main") || low.contains("role=\"main\"");
    let zoom_locked = low.contains("user-scalable=no") || low.contains("user-scalable=0") || low.contains("maximum-scale=1.0") || low.contains("maximum-scale=1\"");
    let (img_total, img_missing_alt) = count_tags_missing_attr(&low, "<img ", "alt=");
    let (inp_total, inp_missing_aria) = count_tags_missing_attr(&low, "<input ", "aria-label");

    let mut issues = Vec::new();
    let mut score: i32 = 100;

    if !has_html_lang {
        score -= 18;
        issues.push("WCAG 3.1.1 (Level A): Missing `lang` attribute on `<html>` root element.");
    }
    if !has_title {
        score -= 15;
        issues.push("WCAG 2.4.2 (Level A): Missing descriptive `<title>` element.");
    }
    if !has_h1 {
        score -= 10;
        issues.push("WCAG 1.3.1 / 2.4.6: No primary `<h1>` heading detected.");
    }
    if !has_main_landmark {
        score -= 8;
        issues.push("WCAG 1.3.1 / ARIA: Missing `<main>` landmark region for screen readers.");
    }
    if zoom_locked {
        score -= 22;
        issues.push("WCAG 1.4.4 (Level AA — Critical EAA Blocker): Viewport disables pinch-to-zoom (`user-scalable=no` / `maximum-scale=1`).");
    }
    if img_missing_alt > 0 {
        score -= (img_missing_alt as i32 * 5).min(25);
        issues.push("WCAG 1.1.1 (Level A): Images found without `alt` text attributes.");
    }

    let final_score = score.clamp(0, 100) as u32;
    let status = if html.is_empty() {
        "UNREACHABLE"
    } else if final_score >= 88 && !zoom_locked && img_missing_alt == 0 {
        "EAA_WCAG_AA_PASS"
    } else if final_score >= 65 {
        "AT_RISK_REMEDIATION_NEEDED"
    } else {
        "NON_COMPLIANT_EAA_2019_882"
    };

    json!({
        "url": url,
        "reachable": !html.is_empty(),
        "wcagScore": if html.is_empty() { 0 } else { final_score },
        "eaaComplianceStatus": status,
        "hasHtmlLang": has_html_lang,
        "hasTitle": has_title,
        "hasH1": has_h1,
        "hasMainLandmark": has_main_landmark,
        "viewportZoomLocked": zoom_locked,
        "totalImages": img_total,
        "imagesMissingAlt": img_missing_alt,
        "totalInputs": inp_total,
        "inputsWithoutAriaLabel": inp_missing_aria,
        "violations": issues
    })
}

pub fn audit_live_url(raw_url: &str) -> Value {
    let trimmed = raw_url.trim();
    let url = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let html = guard::safe_curl(&url, "Mozilla/5.0 (compatible; BahaTechEAAWCAG/1.0)", 10, false, false);
    audit_html_wcag(&url, &html)
}

fn charge_apify_events(count: usize) {
    if count == 0 {
        return;
    }
    let (Ok(token), Ok(run_id)) = (std::env::var("APIFY_TOKEN"), std::env::var("APIFY_ACTOR_RUN_ID")) else {
        return;
    };
    let ns = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let idem = &sha256_hex(format!("{run_id}:{ns}").as_bytes())[..32];
    let body = json!({ "eventName": EVENT_NAME, "count": count }).to_string();
    let cfg = format!(
        "header = \"Authorization: Bearer {}\"\nheader = \"idempotency-key: {idem}\"\nheader = \"Content-Type: application/json\"\n",
        token.replace('"', "")
    );
    let url = format!("https://api.apify.com/v2/actor-runs/{run_id}/charge");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-X", "POST", "-K", "-", "-d", &body, &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(cfg.as_bytes());
        }
        let _ = c.wait();
    }
}

fn run_batch_actor() -> bool {
    let origin = std::env::var("APIFY_META_ORIGIN").unwrap_or_default();
    if origin.eq_ignore_ascii_case("STANDBY") {
        return false;
    }
    let (Ok(ds_id), Ok(kvs_id), Ok(token)) = (
        std::env::var("APIFY_DEFAULT_DATASET_ID"),
        std::env::var("APIFY_DEFAULT_KEY_VALUE_STORE_ID"),
        std::env::var("APIFY_TOKEN"),
    ) else {
        return false;
    };

    let auth = format!("header = \"Authorization: Bearer {}\"\n", token.replace('"', ""));
    let in_url = format!("https://api.apify.com/v2/key-value-stores/{kvs_id}/records/INPUT");
    let mut input_val = Value::Null;
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "8", "-K", "-", &in_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(auth.as_bytes());
        }
        if let Ok(o) = c.wait_with_output() {
            input_val = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
        }
    }

    let mut urls: Vec<String> = input_val
        .get("urls")
        .and_then(|a| a.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).filter(|s| !s.trim().is_empty()).collect())
        .unwrap_or_default();
    if urls.is_empty() {
        urls.push("https://omni.bahatechsoftware.com".into());
    }

    let rows: Vec<Value> = urls.iter().take(100).map(|u| audit_live_url(u)).collect();
    let payload = serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into());
    let ds_url = format!("https://api.apify.com/v2/datasets/{ds_id}/items");
    if let Ok(mut c) = Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "15", "-X", "POST", "-K", "-", "-H", "Content-Type: application/json", "-d", &payload, &ds_url])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        if let Some(mut s) = c.stdin.take() {
            let _ = s.write_all(auth.as_bytes());
        }
        let _ = c.wait();
    }
    charge_apify_events(rows.len());
    true
}

fn handle_http(mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = first.trim().split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let mut content_len = 0usize;
    let mut gw_secret = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if line.to_ascii_lowercase().starts_with("x-mcpize-proxy-secret:") {
            gw_secret = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; content_len.min(1024 * 1024)];
    if content_len > 0 {
        let _ = reader.read_exact(&mut body);
    }

    let send = |st: &mut TcpStream, code: u16, txt: &str| {
        let r = format!(
            "HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{txt}",
            txt.len()
        );
        let _ = st.write_all(r.as_bytes());
    };

    if method == "GET" {
        send(&mut stream, 200, r#"{"service":"wcag-eaa-accessibility-auditor","status":"ready","engine":"100% Rust"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") && !guard::gateway_allows(&gw_secret) {
        send(&mut stream, 401, r#"{"error":"unauthorized gateway"}"#);
        return;
    }
    if method == "POST" && path.starts_with("/mcp") {
        let rpc: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let m = rpc.get("method").and_then(|s| s.as_str()).unwrap_or("");
        let id = rpc.get("id").cloned().unwrap_or(Value::Null);
        let resp = match m {
            "initialize" => json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"wcag-eaa-accessibility-auditor","version":"1.0.0"}}}),
            "tools/list" => json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"audit_url_wcag_eaa","description":"Audit a live webpage against W3C WCAG 2.1 AA and EU Accessibility Act (EAA 2019/882 / BFSG).","inputSchema":{"type":"object","properties":{"url":{"type":"string"}},"required":["url"]}}]}}),
            "tools/call" => {
                let u = rpc.pointer("/params/arguments/url").and_then(|s| s.as_str()).unwrap_or("https://omni.bahatechsoftware.com");
                let res = audit_live_url(u);
                charge_apify_events(1);
                json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":serde_json::to_string_pretty(&res).unwrap_or_default()}]}})
            }
            _ => json!({"jsonrpc":"2.0","id":id,"result":{}}),
        };
        send(&mut stream, 200, &resp.to_string());
        return;
    }
    send(&mut stream, 404, r#"{"error":"Not found"}"#);
}

fn main() {
    if run_batch_actor() {
        return;
    }
    let port = std::env::var("ACTOR_STANDBY_PORT")
        .or_else(|_| std::env::var("PORT"))
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(8080);
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    for s in listener.incoming().flatten() {
        std::thread::spawn(|| handle_http(s));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_missing_lang_alt_and_zoom_lock() {
        let html = r#"<html><head><meta name="viewport" content="width=device-width, user-scalable=no"></head><body><img src="a.jpg"></body></html>"#;
        let res = audit_html_wcag("https://test.eu", html);
        assert_eq!(res["hasHtmlLang"], false);
        assert_eq!(res["viewportZoomLocked"], true);
        assert_eq!(res["imagesMissingAlt"], 1);
        assert!(res["wcagScore"].as_u64().unwrap() < 65);
    }
}
