use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Registry access failed: {0}")]
    Registry(#[from] std::io::Error),

    #[error("Backup file error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("SetupAPI error: {0}")]
    SetupApi(String),

    #[error("Device configuration error: {0}")]
    CfgMgr(String),

    #[error("This action requires administrator rights")]
    NotElevated,

    #[error("The device changed since it was loaded. Refresh and review the changes again.")]
    StaleDevice,

    #[error("Invalid value: {0}")]
    Validation(String),

    #[error("Windows API error: {0}")]
    Windows(String),

    #[error("Backup error: {0}")]
    Backup(String),

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;
