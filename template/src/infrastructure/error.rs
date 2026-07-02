use diesel_async::pooled_connection::bb8::RunError;
use thiserror::Error;

use crate::domain::error::RepositoryError;

#[derive(Debug, Error)]
pub enum DieselRepositoryError {
    #[error("{0}")]
    Pool(String),
    #[error("{0}")]
    Query(String),
}

impl DieselRepositoryError {
    pub fn into_inner(self) -> RepositoryError {
        RepositoryError {
            message: self.to_string(),
        }
    }
}

impl From<diesel::result::Error> for DieselRepositoryError {
    fn from(error: diesel::result::Error) -> Self {
        Self::Query(error.to_string())
    }
}

impl From<diesel_async::pooled_connection::PoolError> for DieselRepositoryError {
    fn from(error: diesel_async::pooled_connection::PoolError) -> Self {
        Self::Pool(error.to_string())
    }
}

impl From<RunError> for DieselRepositoryError {
    fn from(error: RunError) -> Self {
        Self::Pool(error.to_string())
    }
}
