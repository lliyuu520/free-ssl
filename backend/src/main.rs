mod executor;
mod models;
mod routes;
mod store;

use std::{net::SocketAddr, path::PathBuf};

use anyhow::Context;
use axum::Router;
use store::AppState;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    let data_path = PathBuf::from(
        std::env::var("SSL_ADMIN_DB_PATH").unwrap_or_else(|_| "../data/store.db".to_owned()),
    );
    let state = AppState::load(&data_path).context("failed to load sqlite database")?;
    let app: Router = routes::build_router(state);

    let address = std::env::var("SSL_ADMIN_API_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_owned());
    let socket_addr: SocketAddr = address.parse().context("invalid SSL_ADMIN_API_ADDR")?;

    info!("ssl-admin-api listening on {}", socket_addr);

    let listener = tokio::net::TcpListener::bind(socket_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
