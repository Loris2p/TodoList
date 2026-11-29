use std::env;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use TodoList::{
    api,
    db::{self, TaskRepository},
    errors::AppErrors,
};

#[tokio::main]
async fn main() -> Result<(), AppErrors> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug")),
        )
        .init();

    let db = db::connect().await?;
    let repo = TaskRepository::new(&db);
    let app = api::router(repo);

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{port}");
    let tcp_listener = TcpListener::bind(&addr).await?;
    tracing::info!("Serveur HTTP démarré sur {addr}");

    axum::serve(tcp_listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Serveur arrêté proprement");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("impossible d'installer le handler Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("impossible d'installer le handler SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => tracing::info!("Signal SIGINT (Ctrl+C) reçu, arrêt en cours..."),
        () = terminate => tracing::info!("Signal SIGTERM reçu, arrêt en cours..."),
    }
}
