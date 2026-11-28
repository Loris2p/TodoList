mod db;
mod dtos;
mod errors;
mod task;

use crate::errors::AppErrors;
use std::env;

#[tokio::main]
async fn main() -> Result<(), AppErrors> {
let env =    dotenvy::dotenv().ok();
    let db = db::connect().await?;
    Ok(())
}
