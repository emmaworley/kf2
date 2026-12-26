use diesel_async::pooled_connection::deadpool;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid onboarding token")]
    InvalidOnboardingToken,

    #[error("Username already taken")]
    UsernameTaken,

    #[error("Invalid login credentials")]
    InvalidCredentials,
}

#[derive(Debug, Error)]
pub enum Kf2Error {
    #[error(transparent)]
    Auth(#[from] AuthError),

    #[error("Database error")]
    Database(#[from] diesel::result::Error),

    #[error("Database pool error")]
    DatabasePool(#[from] deadpool::PoolError),

    #[error("Background task failed")]
    Task(#[from] tokio::task::JoinError),

    #[error("Password hash error")]
    PasswordHash(#[from] argon2::password_hash::Error),
}

pub type Result<T> = std::result::Result<T, Kf2Error>;
