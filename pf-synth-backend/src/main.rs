use pf_synth_backend::{build_app, config::Config};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Enable logs by default even if RUST_LOG isn't set; allow override via env.
    // Includes our custom targets so south_north + backend logs appear.
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,pf-backend=info,south_north=info,tower_http=info,axum=info"));
    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer().with_target(true))
        .init();

    let cfg = Config::from_env();
    cfg.validate()?;
    cfg.ensure_dirs()?;

    let app = build_app(&cfg);

    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    tracing::info!(target: "pf-backend", "listening on {}", cfg.bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}
