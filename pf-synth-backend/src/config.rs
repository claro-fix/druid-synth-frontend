use std::{env, path::PathBuf, fs};
use anyhow::{bail, Result};
use axum::http::{HeaderValue, Uri};

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub render_tmp_dir: PathBuf,
    pub index_name: String,
    pub allow_origin: Option<String>,
    pub bind_addr: String,
    pub fsync_writes: bool,
    pub render_timeout_ms: u64,
    pub max_render_px: u32,
    pub max_render_concurrency: u32,
}

impl Config {
    pub fn from_env() -> Self {
        let data_dir = env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string());
        let render_tmp_dir = env::var("RENDER_TMP_DIR").unwrap_or_else(|_| format!("{}/renders", data_dir));
        let index_name = env::var("INDEX_NAME").unwrap_or_else(|_| "index-local.json".to_string());
        let allow_origin = env::var("ALLOW_ORIGIN").ok();
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
        let fsync_writes = env::var("FSYNC_WRITES").ok().map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(true);
        let render_timeout_ms = env::var("RENDER_TIMEOUT_MS").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(20_000);
        let max_render_px = env::var("MAX_RENDER_PX").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(5_600);
        let max_render_concurrency = env::var("MAX_RENDER_CONCURRENCY").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(4);

        let cfg = Self {
            data_dir: PathBuf::from(&data_dir),
            render_tmp_dir: PathBuf::from(render_tmp_dir),
            index_name,
            allow_origin,
            bind_addr,
            fsync_writes,
            render_timeout_ms,
            max_render_px,
            max_render_concurrency,
        };
        cfg
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        fs::create_dir_all(&self.render_tmp_dir)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        // bind_addr must parse
        if self.bind_addr.parse::<std::net::SocketAddr>().is_err() {
            bail!("invalid bind_addr")
        }
        // allow_origin if present must be '*' or comma-separated list of valid header values
        if let Some(ref ao) = self.allow_origin {
            if ao != "*" {
                for s in ao.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                    // Require a well-formed http/https URI with authority
                    let uri: Uri = s.parse().map_err(|_| anyhow::anyhow!("invalid allow_origin entry"))?;
                    let scheme_ok = matches!(uri.scheme_str(), Some("http") | Some("https"));
                    if !scheme_ok || uri.authority().is_none() {
                        bail!("invalid allow_origin entry")
                    }
                    // Also ensure header value encoding is valid for CORS headers
                    if HeaderValue::from_str(s).is_err() {
                        bail!("invalid allow_origin entry")
                    }
                }
            }
        }
        if self.max_render_px == 0 {
            bail!("MAX_RENDER_PX must be > 0")
        }
        if self.max_render_concurrency == 0 {
            bail!("MAX_RENDER_CONCURRENCY must be > 0")
        }
        Ok(())
    }
}
