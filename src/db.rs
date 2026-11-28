use std::env;
use crate::errors::AppErrors;

pub async fn connect()-> Result<mongodb::Database, AppErrors>{
    let client = mongodb::Client::with_uri_str(env::var("MONGODB_URI")?).await?;
    let db = client.database(&env::var("MONGODB_DB_NAME")?);
    db.run_command(mongodb::bson::doc! {"ping" :1}).await?;
    println!("connexion à la bdd ok");
    Ok(db)
}