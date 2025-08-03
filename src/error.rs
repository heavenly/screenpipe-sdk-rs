use thiserror::Error;

pub type Result<T> = std::result::Result<T, ScreenpipeError>;

#[derive(Error, Debug)]
pub enum ScreenpipeError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("JSON serialization/deserialization error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("URL parsing error: {0}")]
    UrlParse(#[from] url::ParseError),
    
    #[error("API error: {status} - {message}")]
    Api { status: u16, message: String },
    
    #[error("Invalid configuration: {0}")]
    Config(String),
    
    #[error("Server error: {0}")]
    Server(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
}
