#[expect(dead_code)]
mod db;
#[expect(dead_code)]
mod dtos;
#[expect(dead_code)]
mod errors;
#[expect(dead_code)]
mod task;

use crate::errors::AppErrors;

#[tokio::main]
async fn main() -> Result<(), AppErrors> {
    let env = dotenvy::dotenv().ok();
    let db = db::connect().await?;
    Ok(())
}
