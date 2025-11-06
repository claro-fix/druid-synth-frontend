use gloo::net::http::Request;
use pf_synth_shared::PfSynthPreset;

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

pub async fn list_presets() -> Result<PresetIndexList, String> {
    let resp = Request::get("/api/presets").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PresetIndexList>().await.map_err(|e| e.to_string())
}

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

pub async fn delete_preset(hash: &str) -> Result<(), String> {
    let resp = Request::delete(&format!("/api/presets/{}", hash)).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize)]
struct RenameBody<'a> {
    from: &'a str,
    to: &'a str,
}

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

pub async fn render_png(preset: &PfSynthPreset, size: RenderSize, include_label: bool) -> Result<Vec<u8>, String> {
    let payload = render_request_payload(preset, size, include_label);
    let resp = Request::post("/api/render")
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&payload).map_err(|e| e.to_string())?)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.binary().await.map_err(|e| format!("binary: {:?}", e))
}

pub async fn export_sdif(hash: &str) -> Result<Vec<u8>, String> {
    let resp = Request::get(&format!("/api/presets/{}/sdif", hash)).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.binary().await.map_err(|e| format!("binary: {:?}", e))
}

pub async fn import_sdif(bytes: Vec<u8>) -> Result<PfSynthPreset, String> {
    let resp =
        Request::post("/api/presets/import/sdif").header("Content-Type", "application/octet-stream").body(bytes).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    resp.json::<PfSynthPreset>().await.map_err(|e| e.to_string())
}
