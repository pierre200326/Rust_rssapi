mod api;
mod db;

use tokio::net::TcpListener;
use tracing::{error, info};

pub fn env_get(env: &'static str) -> String {
    match std::env::var(env) {
        Ok(val) => val,
        Err(_) => {
            error!("Could not get env {env}");
            std::process::exit(1);
        }
    }
}

pub fn init_logger() {
    let filter = tracing_subscriber::EnvFilter::builder()
        .with_env_var("LOG_LEVEL")
        .with_default_directive(tracing_subscriber::filter::LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_logger();

    let db_url = env_get("DATABASE_URL");
    let jwt_secret = env_get("JWT_SECRET");
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    //Connect db
    let db = match db::init(&db_url).await {
        Ok(db) => db,
        Err(err) => {
            error!("Failed to connect to database: {err}");
            std::process::exit(1);
        }
    };

    let listener = match TcpListener::bind(format!("0.0.0.0:{port}")).await {
        Ok(l) => l,
        Err(err) => {
            error!("Failed to bind to port {port}: {err}");
            std::process::exit(1);
        }
    };

    let state = api::AppState { db, jwt_secret };

    info!("Api has started on port {port}");
    _ = axum::serve(listener, api::app(state)).await;
}
