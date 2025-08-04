use dotenv::dotenv;
use std::sync::Arc;
use crate::app_server::application_server::app_server;
use crate::app_server::config::create_config;
use crate::app_server::result::AppResult;

pub mod api;
pub mod app_server;

#[tokio::main]
async fn main() -> AppResult<()> {
    dotenv().ok();

    let config = create_config()?;

    println!("{config:#?}");

    app_server(Arc::new(config)).await?;

    Ok(())
}
