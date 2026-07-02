use anyhow::Result;
use std::sync::Arc;

use axum::serve;
use tokio::net::TcpListener;
use tracing::info;

use {{ crate_name }}::{
    container::Container,
    create_app::create_app,
    infrastructure::{config::Settings, telemetry::{init_metrics, init_tracing}},
};

#[tokio::main]
async fn main() -> Result<()> {
    let settings = Settings::load()?;
    let _tracing_guard = init_tracing(&settings.logging)?;
    let prometheus_handle = init_metrics()?;
    let container = Arc::new(Container::new(&settings).await?);
    let app = create_app(container, prometheus_handle);
    let addr = settings.server.socket_addr();
    let listener = TcpListener::bind(addr).await?;

    info!("listening on {}", listener.local_addr()?);
    serve(listener, app).await?;
    Ok(())
}
