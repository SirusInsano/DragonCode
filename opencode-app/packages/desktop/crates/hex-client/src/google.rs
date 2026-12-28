//! Google Gemini Transcribe 1 (Gemini API Interactions endpoint) for a WAV the app recorded
//! itself. Used by the dictation feature when the user picks Google instead of Hex.

use serde_json::{Value, json};

/// The model id on the Gemini API (`gemini-transcribe-1`).
pub const GOOGLE_TRANSCRIBE_MODEL: &str = "gemini-transcribe-1";
/// Where a user gets an API key for the model.
pub const GOOGLE_KEY_URL: &str = "https://aistudio.google.com/app/apikey";

const ENDPOINT: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";
const API_REVISION: &str = "2026-05-20";

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// The transcript from an Interactions reply: `output_text`, or the text parts in `steps` when
/// the reply carries them separately.
fn output_text(v: &Value) -> String {
    if let Some(s) = v["output_text"].as_str().filter(|s| !s.trim().is_empty()) {
        return s.to_owned();
    }
    let mut out = String::new();
    let collect = |parts: &Value, out: &mut String| {
        if let Some(items) = parts.as_array() {
            for item in items {
                if let Some(s) = item["text"].as_str().filter(|s| !s.is_empty()) {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(s.trim());
                }
            }
        }
    };
    if let Some(steps) = v["steps"].as_array() {
        for step in steps {
            collect(&step["content"], &mut out);
        }
    }
    if out.is_empty() {
        collect(&v["outputs"], &mut out);
    }
    out
}

/// Transcribes a 16 kHz mono WAV with Gemini Transcribe 1 in Smart mode (punctuation, filler
/// removal, formatting). Returns the transcript, or a short reason the request failed.
#[cfg(not(target_arch = "wasm32"))]
pub fn google_transcribe(key: &str, wav: &[u8]) -> Result<String, String> {
    use std::time::Duration;

    let key = key.trim();
    if key.is_empty() {
        return Err("Cole sua API key do Google no botao Google".into());
    }
    let body = json!({
        "model": GOOGLE_TRANSCRIBE_MODEL,
        "input": [{
            "type": "audio",
            "data": base64(wav),
            "mime_type": "audio/wav"
        }],
        "generation_config": {
            "transcription_config": { "mode": "smart" }
        }
    })
    .to_string();
    let config = net_trust::with_external_buffers(net_trust::agent_config())
        .timeout_global(Some(Duration::from_secs(120)))
        .http_status_as_error(false);
    let agent = net_trust::build_agent(config.build());
    let mut resp = agent
        .post(ENDPOINT)
        .header("x-goog-api-key", key)
        .header("Content-Type", "application/json")
        .header("Api-Revision", API_REVISION)
        .send(body.as_bytes())
        .map_err(|e| format!("Google nao respondeu ({e})"))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status >= 400 {
        let detail = v["error"]["message"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| (!text.trim().is_empty()).then_some(text.trim()))
            .unwrap_or("pedido recusado");
        return Err(match status {
            400 | 401 | 403 => format!("Google recusou a API key ({status})"),
            429 => "Google: limite de requisicoes, espere um pouco".to_string(),
            _ => format!("Google erro {status}: {}", truncate(detail, 140)),
        });
    }
    let words = output_text(&v);
    if words.trim().is_empty() {
        Err("Google nao ouviu nada".into())
    } else {
        Ok(words.trim().to_owned())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// The browser build cannot record a microphone or reach the endpoint from here.
#[cfg(target_arch = "wasm32")]
pub fn google_transcribe(_key: &str, _wav: &[u8]) -> Result<String, String> {
    Err("Google dictation is desktop-only".into())
}
