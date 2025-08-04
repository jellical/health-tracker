use crate::app_server::error::AppError;

pub type AppResult<T> = Result<T, AppError>;
