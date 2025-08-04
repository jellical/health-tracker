use crate::api::get_base_route;
use axum::Router;
use std::sync::Arc;
use std::time::Duration;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tokio::net::TcpListener;
use crate::app_server::config::AppConfig;
use crate::app_server::result::AppResult;

pub struct AppState {
    pub pool: DatabaseConnection,
    pub app_config: Arc<AppConfig>,
}

pub async fn app_server(app_config: Arc<AppConfig>) -> AppResult<()> {

    let mut opt = ConnectOptions::new(app_config.database_url.clone());
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true)
        .sqlx_logging_level(log::LevelFilter::Info);

    let db = Database::connect(opt).await?;

    println!("Database connection established");

    let listener = TcpListener::bind(format!("{}:{}", app_config.host, app_config.port)).await?;

    let shared_state = Arc::new(AppState { pool: db, app_config });

    let router = Router::new().merge(get_base_route()).with_state(shared_state);

    axum::serve(listener, router).await?;

    Ok(())
}
