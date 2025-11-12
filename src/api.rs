use gloo::net::http::Request;
use pf_synth_shared::PfSynthPreset;

#[cfg(feature = "legacy-presets")]
use crate::core::{render_request_payload, RenderSize};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PresetIndexEntry {
    pub name: String,
    pub hash: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PresetIndexList {
    pub entries: Vec<PresetIndexEntry>,
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn list_presets() -> Result<PresetIndexList, String> {
    let resp = Request::get("/api/presets").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PresetIndexList>().await.map_err(|e| e.to_string())
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn get_preset(hash: &str) -> Result<PfSynthPreset, String> {
    let resp = Request::get(&format!("/api/presets/{}", hash)).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PfSynthPreset>().await.map_err(|e| e.to_string())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PostPresetBody<'a> {
    pub preset: &'a PfSynthPreset,
    pub name: &'a str,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PostPresetResp {
    pub hash: String,
    pub name: String,
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn post_preset(preset: &PfSynthPreset, name: &str) -> Result<PostPresetResp, String> {
    let body = PostPresetBody { preset, name };
    let resp = Request::post("/api/presets")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&body).map_err(|e| e.to_string())?)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PostPresetResp>().await.map_err(|e| e.to_string())
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn delete_preset(hash: &str) -> Result<(), String> {
    let resp = Request::delete(&format!("/api/presets/{}", hash)).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize)]
#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
struct RenameBody<'a> {
    from: &'a str,
    to: &'a str,
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn rename_preset(from: &str, to: &str, fail_on_conflict: bool) -> Result<(), String> {
    let url = if fail_on_conflict { "/api/presets/rename?fail_on_conflict=1" } else { "/api/presets/rename" };
    let body = RenameBody { from, to };
    let resp = Request::post(url)
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&body).map_err(|e| e.to_string())?)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    Ok(())
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn render_png(preset: &PfSynthPreset, size: RenderSize, include_label: bool, v_values: Option<&[f32]>) -> Result<Vec<u8>, String> {
    let payload = render_request_payload(preset, size, include_label, v_values);
    let resp = Request::post("/api/render")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&payload).map_err(|e| e.to_string())?)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        // Try to parse structured error {code,message}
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

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn export_sdif(hash: &str) -> Result<Vec<u8>, String> {
    let resp = Request::get(&format!("/api/presets/{}/sdif", hash)).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.binary().await.map_err(|e| format!("binary: {:?}", e))
}

#[cfg(feature = "legacy-presets")]
#[allow(dead_code)] // TODO(remove-legacy-presets)
pub async fn import_sdif(bytes: Vec<u8>) -> Result<PfSynthPreset, String> {
    let resp =
        Request::post("/api/presets/import/sdif").header("Content-Type", "application/octet-stream").body(bytes).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PfSynthPreset>().await.map_err(|e| e.to_string())
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Limits {
    pub max_render_px: u32,
    #[allow(dead_code)] // TODO: expose in UI/help; kept for API completeness
    pub render_timeout_ms: u64,
}

pub async fn get_limits() -> Result<Limits, String> {
    let resp = Request::get("/api/limits").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<Limits>().await.map_err(|e| e.to_string())
}
