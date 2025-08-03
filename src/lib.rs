//! # Screenpipe SDK for Rust
//! 
//! A client library for making HTTP calls to the Screenpipe localhost API.
//! 
//! ## Quick Start
//! 
//! ```
//! use screenpipe_sdk_rs::{ScreenpipeClient, models::SearchRequest};
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ScreenpipeClient::new("http://localhost:3030")?;
//!     
//!     // Check health
//!     let health = client.health().await?;
//!     println!("Server status: {}", health.status);
//!     
//!     // Search content
//!     let search_params = SearchRequest {
//!         q: Some("hello world".to_string()),
//!         limit: Some(10),
//!         ..Default::default()
//!     };
//!     let results = client.search(search_params).await?;
//!     println!("Found {} results", results.data.len());
//!     
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod models;
pub mod error;
pub mod endpoints;

pub use client::ScreenpipeClient;
pub use error::{ScreenpipeError, Result};
pub use models::*;

// Re-export commonly used types
pub use chrono::{DateTime, Utc};
pub use serde_json::Value;
