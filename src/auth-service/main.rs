use anyhow::Result;
use dotenvy::dotenv;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tonic::transport::Server;

mod auth;
mod models;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let addr = "0.0.0.0:50051".parse()?;

    let db_pool = PgPoolOptions::new()
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();

    // Next, i should create AuthService

    unreachable!()
}
