use crate::{
    models::*,
    error::{ScreenpipeError, Result},
    endpoints::*,
};
use reqwest::{Client as HttpClient, Response};
use serde::de::DeserializeOwned;
use std::time::Duration;
use std::collections::HashMap;  // Add this line
use chrono::{DateTime, Utc};    // Add this line
use url::Url;


/// Main client for interacting with the Screenpipe API
#[derive(Debug, Clone)]
pub struct ScreenpipeClient {
    base_url: Url,
    client: HttpClient,
}

impl ScreenpipeClient {
    /// Create a new ScreenpipeClient
    /// 
    /// # Arguments
    /// * `base_url` - The base URL of the Screenpipe server (e.g., "http://localhost:3030")
    /// 
    /// # Example
    /// ```
    /// use screenpipe_sdk_rs::ScreenpipeClient;
    /// 
    /// let client = ScreenpipeClient::new("http://localhost:3030")?;
    /// ```
    pub fn new(base_url: &str) -> Result<Self> {
        let base_url = Url::parse(base_url)?;
        let client = HttpClient::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        Ok(Self { base_url, client })
    }

    /// Create a new ScreenpipeClient with custom HTTP client configuration
    pub fn with_client(base_url: &str, client: HttpClient) -> Result<Self> {
        let base_url = Url::parse(base_url)?;
        Ok(Self { base_url, client })
    }

    // Internal helper methods
    pub async fn handle_response<T: DeserializeOwned>(response: Response) -> Result<T> {
        let status = response.status();
        
        if status.is_success() {
            Ok(response.json().await?)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            let error_message = if let Ok(error_json) = serde_json::from_str::<serde_json::Value>(&error_text) {
                error_json.get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or(&error_text)
                    .to_string()
            } else {
                error_text
            };

            match status.as_u16() {
                404 => Err(ScreenpipeError::NotFound(error_message)),
                400 => Err(ScreenpipeError::BadRequest(error_message)),
                500..=599 => Err(ScreenpipeError::Server(error_message)),
                _ => Err(ScreenpipeError::Api {
                    status: status.as_u16(),
                    message: error_message,
                }),
            }
        }
    }

    pub fn build_url(&self, path: &str) -> Result<Url> {
        self.base_url.join(path).map_err(|e| e.into())
    }

    // Public API Methods

    /// Get server health status
    pub async fn health(&self) -> Result<HealthResponse> {
        health::get_health(self).await
    }

    /// Search for content
    pub async fn search(&self, params: SearchRequest) -> Result<SearchResponse> {
        search::search_content(self, params).await
    }

    /// List available audio devices
    pub async fn list_audio_devices(&self) -> Result<Vec<AudioDevice>> {
        devices::list_audio_devices(self).await
    }

    /// List available monitors
    pub async fn list_monitors(&self) -> Result<Vec<Monitor>> {
        devices::list_monitors(self).await
    }

    /// Add tags to content
    pub async fn add_tags(&self, content_type: &str, id: &str, tags: Vec<String>) -> Result<TagsResponse> {
        tags::add_tags(self, content_type, id, TagsRequest { tags }).await
    }

    /// Remove tags from content
    pub async fn remove_tags(&self, content_type: &str, id: &str, tags: Vec<String>) -> Result<TagsResponse> {
        tags::remove_tags(self, content_type, id, TagsRequest { tags }).await
    }

    /// Get pipe information
    pub async fn get_pipe_info(&self, pipe_id: &str) -> Result<PipeInfo> {
        pipes::get_pipe_info(self, pipe_id).await
    }

    /// List all pipes
    pub async fn list_pipes(&self) -> Result<Vec<PipeInfo>> {
        pipes::list_pipes(self).await
    }

    /// Download a pipe from URL
    pub async fn download_pipe(&self, url: &str) -> Result<PipeResponse> {
        pipes::download_pipe(self, DownloadPipeRequest { url: url.to_string() }).await
    }

    /// Enable a pipe
    pub async fn enable_pipe(&self, pipe_id: &str) -> Result<PipeResponse> {
        pipes::enable_pipe(self, PipeActionRequest { pipe_id: pipe_id.to_string() }).await
    }

    /// Disable a pipe
    pub async fn disable_pipe(&self, pipe_id: &str) -> Result<PipeResponse> {
        pipes::disable_pipe(self, PipeActionRequest { pipe_id: pipe_id.to_string() }).await
    }

    /// Update pipe configuration
    pub async fn update_pipe_config(&self, pipe_id: &str, config: HashMap<String, serde_json::Value>) -> Result<PipeResponse> {
        pipes::update_pipe_config(self, UpdatePipeConfigRequest { pipe_id: pipe_id.to_string(), config }).await
    }

    /// Execute raw SQL query
    pub async fn execute_raw_sql(&self, query: &str) -> Result<serde_json::Value> {
        let url = self.build_url("/raw_sql")?;
        let response = self.client
            .post(url)
            .json(&RawSqlRequest { query: query.to_string() })
            .send()
            .await?;
        
        Self::handle_response(response).await
    }

    /// Add content to the database
    pub async fn add_content(&self, request: AddContentRequest) -> Result<SuccessResponse> {
        let url = self.build_url("/add")?;
        let response = self.client
            .post(url)
            .json(&request)
            .send()
            .await?;
        
        Self::handle_response(response).await
    }

    /// Control input (experimental)
    pub async fn input_control(&self, action: InputAction) -> Result<SuccessResponse> {
        let url = self.build_url("/experimental/input_control")?;
        let response = self.client
            .post(url)
            .json(&InputControlRequest { action })
            .send()
            .await?;
        
        Self::handle_response(response).await
    }

    /// Merge videos (experimental)
    pub async fn merge_videos(&self, video_paths: Vec<String>) -> Result<MergeVideosResponse> {
        let url = self.build_url("/experimental/frames/merge")?;
        let response = self.client
            .post(url)
            .json(&MergeVideosRequest { video_paths })
            .send()
            .await?;
        
        Self::handle_response(response).await
    }

    /// Stream frames (returns a stream)
    pub async fn stream_frames(&self, start_time: Option<DateTime<Utc>>, end_time: Option<DateTime<Utc>>) -> Result<impl futures::Stream<Item = Result<StreamFrame>>> {
        streaming::stream_frames(self, start_time, end_time).await
    }

    // Internal getter for endpoints
    pub(crate) fn get_client(&self) -> &HttpClient {
        &self.client
    }
}
