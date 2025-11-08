use std::{io::Error, net::SocketAddr};
use axum::{routing::post, Router};
use axum_server::tls_rustls::RustlsConfig;
use tracing::info;

mod crypto;
mod handlers;
use handlers::{login, register};

use crate::handlers::auth_methods;
mod models;
mod utils;

#[derive(Clone)]
pub struct CoreState {
    pub config: ini::Ini,
    pub mongodb: mongodb::Database,
    pub memcache: memcache::Client
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    // Load config file
    let config = ini::Ini::load_from_file("config.ini").unwrap();
    // Subscribe tracing
    tracing_subscriber::fmt::init();

    // Connect to DBs
    let core_state = CoreState {
        config: config.clone(),
        mongodb: mongodb::Client::with_uri_str(config.get_from(Some("MongoDB"), "CONNECT_URI").unwrap()).await
            .expect("Failed to connect to MongoDB").database("db"),
        memcache: memcache::Client::connect(config.get_from(Some("Memcached"), "CONNECT_URI").unwrap())
            .expect("Failed to connect to memcached")
    };

    // Define routes
    let app = Router::new()
        .route("/login", post(login::login))
        .route("/register", post(register::register))
        .route("/check-session", post(auth_methods::session::check))
        .route("/delete-session", post(auth_methods::session::delete))
        .with_state(core_state);

    // Define CA
    let tls_config = RustlsConfig::from_pem_file(
        config.get_from(Some("Core"), "TLS_CERT_PATH").unwrap(),
        config.get_from(Some("Core"), "TLS_KEY_PATH").unwrap(),
    )
    .await?;

    // Binding server
    let addr: SocketAddr = format!("127.0.0.1:{}", 
        config.get_from(Some("Core"), "CONNECT_PORT").unwrap()
    ).parse().unwrap();
    info!("Listening on {}", addr);
    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}