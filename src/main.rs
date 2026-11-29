mod api;
mod db;
mod dtos;
mod errors;
mod task;

use tokio::net::TcpListener;

use crate::{db::TaskRepository, errors::AppErrors};
use std::env;
#[tokio::main]
async fn main() -> Result<(), AppErrors> {
    dotenvy::dotenv().ok();
    let db = db::connect().await?;
    let repo = TaskRepository::new(&db);
    let app = api::router(repo);
    let port = env::var("PORT").unwrap_or("3000".to_string());
    let addr = format!("0.0.0.0:{port}");
    let tcp_listener = TcpListener::bind(&addr).await?;
    println!("application ouverte à l'addresse : {addr}");
    axum::serve(tcp_listener, app).await?;

    Ok(())
}
