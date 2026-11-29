use std::env;
use tokio::net::TcpListener;

use TodoList::{
    api,
    db::{self, TaskRepository},
    errors::AppErrors,
};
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
