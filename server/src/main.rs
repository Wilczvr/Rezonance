use std::net::SocketAddr;
use std::path::PathBuf;

use rezonance_server::{build_router, AppService, Database, HttpConfig};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(4175);
    let db_path = std::env::var("REZONANCE_DATABASE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".data/rezonance.sqlite"));
    let public_origin = std::env::var("PUBLIC_ORIGIN").ok();
    let static_dir = std::env::var("REZONANCE_DIST")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            let dist = PathBuf::from("dist");
            dist.exists().then_some(dist)
        });

    let db = Database::open(&db_path)?;
    let service = AppService::new(db);

    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    let listener = TcpListener::bind(addr).await?;
    let bound = listener.local_addr()?;

    let config =
        HttpConfig::for_local_port(bound.port(), public_origin.as_deref(), static_dir)?;
    let app = build_router(service, config);

    tracing::info!(
        url = %format!("http://{bound}"),
        database = %db_path.display(),
        "Rezonance Rust server listening"
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
