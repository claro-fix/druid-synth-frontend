pub mod presets_client;

use gloo::net::http::Request;
#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
use std::{cell::RefCell, thread_local};

const RENDER_DOC_PATH: &str = "/api/render_doc";

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
thread_local! {
    static LAST_RENDER_DOC: RefCell<Option<serde_json::Value>> = RefCell::new(None);
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn take_last_render_doc() -> Option<serde_json::Value> {
    LAST_RENDER_DOC.with(|slot| slot.borrow_mut().take())
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
fn stub_png_bytes() -> Vec<u8> {
    // 1x1 transparent PNG
    const BYTES: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\nIDATx\x9cc```\x00\x00\x00\x04\x00\x01\r\n-\xb4\x00\x00\x00\x00IEND\xaeB`\x82";
    BYTES.to_vec()
}

// Active render endpoint: posts CanvasDocument payloads to render_doc.
pub async fn render_doc(payload: serde_json::Value) -> Result<Vec<u8>, String> {
    #[cfg(all(target_arch = "wasm32", feature = "test-api"))]
    {
        LAST_RENDER_DOC.with(|slot| *slot.borrow_mut() = Some(payload.clone()));
        return Ok(stub_png_bytes());
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "test-api")))]
    {
        let resp = Request::post(RENDER_DOC_PATH)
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
        return resp.binary().await.map_err(|e| format!("binary: {:?}", e));
    }
}

#[cfg(test)]
mod tests {
    use super::RENDER_DOC_PATH;

    #[test]
    fn render_doc_path_is_v2_only() {
        assert_eq!(RENDER_DOC_PATH, "/api/render_doc");
    }
}
