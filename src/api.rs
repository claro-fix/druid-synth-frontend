pub mod presets_client;
use gloo::net::http::Request;

// Active render endpoint: posts parameter payloads (modern path).
// This keeps the surface minimal and avoids unused DTO structs.
// If future preset management is reintroduced, add a dedicated module (api_preset.rs).
//
// Errors: attempts to parse structured {code,message}; falls back to status/text.
// Returns raw PNG bytes.
// Determinism: request body produced upstream; this layer only serializes and forwards.
//
// NOTE: This function intentionally remains un-gated by features for simplicity. The
// persistence feature does not affect network shape.
// New: Post PfSynthArgs-like params payload directly
pub async fn render_png_params(payload: serde_json::Value) -> Result<Vec<u8>, String> {
    let resp = Request::post("/api/render")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&payload).map_err(|e| e.to_string())?)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_else(|_| String::new());
        let (code, message) = match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(v) => {
                let code = v.get("code").and_then(|c| c.as_str()).map(|s| s.to_string());
                let msg = v.get("message").and_then(|m| m.as_str()).unwrap_or("").to_string();
                (code, if msg.is_empty() { format!("status {}", status) } else { msg })
            }
            Err(_) => (None, if text.is_empty() { format!("status {}", status) } else { text }),
        };
        return Err(format!(
            "status {}{}{}",
            status,
            code.as_ref().map(|c| format!(" (code {})", c)).unwrap_or_default(),
            if message.is_empty() { String::new() } else { format!(": {}", message) }
        ));
    }
    resp.binary().await.map_err(|e| format!("binary: {:?}", e))
}

// Removed: export/import SDIF and limits endpoint (unused in current UI).
// Reintroduce under a focused feature flag with tests if required.
