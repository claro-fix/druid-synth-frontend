use std::{env, path::PathBuf, fs};

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub render_tmp_dir: PathBuf,
    pub index_name: String,
    pub allow_origin: Option<String>,
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> Self {
        let data_dir = env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string());
        let render_tmp_dir = env::var("RENDER_TMP_DIR").unwrap_or_else(|_| format!("{}/renders", data_dir));
        let index_name = env::var("INDEX_NAME").unwrap_or_else(|_| "index-local.json".to_string());
        let allow_origin = env::var("ALLOW_ORIGIN").ok();
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

        let cfg = Self {
            data_dir: PathBuf::from(&data_dir),
            render_tmp_dir: PathBuf::from(render_tmp_dir),
            index_name,
            allow_origin,
            bind_addr,
        };
        cfg
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        fs::create_dir_all(&self.render_tmp_dir)?;
        Ok(())
    }
}
