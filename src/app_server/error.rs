use config::ConfigError;
use sea_orm::DbErr;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    ConfigError(#[from] ConfigError),
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    DBError(#[from] DbErr),
}
