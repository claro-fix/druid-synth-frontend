use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct NamedHash {
    pub name: String,
    pub hash: String,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct PresetsList {
    pub entries: Vec<NamedHash>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct SavePresetResponse {
    pub hash: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
    #[allow(dead_code)]
    pub trace_id: Option<String>,
}

#[derive(thiserror::Error, Debug)]
pub enum ClientError {
    #[error("network error: {0}")]
    Network(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("internal: {0}")]
    Internal(String),
    #[error("decode: {0}")]
    Decode(String),
}

pub(crate) fn classify_status(status: u16, body: Option<ApiErrorBody>) -> ClientError {
    let msg = body.map(|b| format!("{}: {}", b.code, b.message)).unwrap_or_else(|| format!("status {}", status));
    match status {
        404 => ClientError::NotFound(msg),
        409 => ClientError::Conflict(msg),
        400 => ClientError::Invalid(msg),
        500 | 502 | 503 | 504 => ClientError::Internal(msg),
        _ => ClientError::Network(msg),
    }
}

#[cfg(target_arch = "wasm32")]
pub mod wasm {
    use super::*;
    use gloo_net::http::Request;

    pub async fn list() -> Result<PresetsList, ClientError> {
        let resp = Request::get("/api/presets").send().await.map_err(|e| ClientError::Network(e.to_string()))?;
        map_json(resp).await
    }

    pub async fn get(hash: &str) -> Result<pf_synth_shared::PfSynthPreset, ClientError> {
        let url = format!("/api/presets/{}", hash);
        let resp = Request::get(&url).send().await.map_err(|e| ClientError::Network(e.to_string()))?;
        map_json(resp).await
    }

    #[derive(Serialize)]
    struct SaveBody<'a> {
        preset: &'a pf_synth_shared::PfSynthPreset,
        name: &'a str,
    }

    pub async fn save(name: &str, preset: &pf_synth_shared::PfSynthPreset, fail_on_conflict: bool) -> Result<SavePresetResponse, ClientError> {
        let q = if fail_on_conflict { "?fail_on_conflict=1" } else { "" };
        let url = format!("/api/presets{}", q);
        let body = SaveBody { preset, name };
        let resp =
            Request::post(&url).json(&body).map_err(|e| ClientError::Decode(e.to_string()))?.send().await.map_err(|e| ClientError::Network(e.to_string()))?;
        map_json(resp).await
    }

    pub async fn delete(hash: &str) -> Result<(), ClientError> {
        let url = format!("/api/presets/{}", hash);
        let resp = Request::delete(&url).send().await.map_err(|e| ClientError::Network(e.to_string()))?;
        map_empty(resp).await
    }

    async fn map_json<T: for<'de> serde::Deserialize<'de>>(resp: gloo_net::http::Response) -> Result<T, ClientError> {
        let status = resp.status();
        if status >= 200 && status < 300 {
            let v = resp.json::<T>().await.map_err(|e| ClientError::Decode(e.to_string()))?;
            Ok(v)
        } else {
            let body = resp.json::<ApiErrorBody>().await.ok();
            Err(super::classify_status(status, body))
        }
    }

    async fn map_empty(resp: gloo_net::http::Response) -> Result<(), ClientError> {
        let status = resp.status();
        if status >= 200 && status < 300 {
            Ok(())
        } else {
            let body = resp.json::<ApiErrorBody>().await.ok();
            Err(super::classify_status(status, body))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub mod native_stub {
    // Native build stub for tests/compilation. Real HTTP calls only under wasm.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_basic_codes() {
        let e = classify_status(404, None);
        assert!(matches!(e, ClientError::NotFound(_)));
        let e = classify_status(409, None);
        assert!(matches!(e, ClientError::Conflict(_)));
        let e = classify_status(400, None);
        assert!(matches!(e, ClientError::Invalid(_)));
        for code in [500, 502, 503, 504] {
            let e = classify_status(code, None);
            assert!(matches!(e, ClientError::Internal(_)));
        }
        let e = classify_status(418, None);
        assert!(matches!(e, ClientError::Network(_)));
    }

    #[test]
    fn classify_uses_body_message() {
        let body = ApiErrorBody { code: "name_conflict".into(), message: "Name already exists".into(), trace_id: None };
        let e = classify_status(409, Some(body));
        match e {
            ClientError::Conflict(msg) => assert!(msg.contains("name_conflict") && msg.contains("exists")),
            _ => panic!("wrong variant"),
        }
    }
}
