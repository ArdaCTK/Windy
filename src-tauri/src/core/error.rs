use thiserror::Error;

#[derive(Error, Debug)]
pub enum WindyError {
    #[error("Widget not found: {0}")]
    WidgetNotFound(String),

    #[error("Config parse error: {0}")]
    ConfigParse(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Render error: {0}")]
    Render(String),

    #[error("Tauri error: {0}")]
    Tauri(String),

    #[error("Anyhow: {0}")]
    Anyhow(#[from] anyhow::Error),
}

pub type WindyResult<T> = Result<T, WindyError>;
