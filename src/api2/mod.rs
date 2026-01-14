pub mod presets_client;

use gloo::net::http::Request;
use pf_synth_shared::CanvasDocument;

// Active render endpoint: posts parameter payloads.
pub async fn render_png_params(payload: serde_json::Value) -> Result<Vec<u8>, String> {
    let resp = Request::post("/api/render")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&payload).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?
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

// Document render endpoint: posts full CanvasDocument + target size.
pub async fn render_doc(doc: &CanvasDocument, width: u32, height: u32, include_label: bool) -> Result<Vec<u8>, String> {
    let payload = serde_json::json!({
        "document": doc,
        "size": { "width": width, "height": height },
        "include_label": include_label,
    });
    let resp = Request::post("/api/render_doc")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&payload).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?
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
