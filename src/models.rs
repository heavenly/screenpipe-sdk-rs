use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

// Search Models
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SearchRequest {
    pub q: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub content_type: Option<ContentType>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub app_name: Option<String>,
    pub window_name: Option<String>,
    pub include_frames: Option<bool>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentType {
    OCR,
    Audio,
    FTS,
    All,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub data: Vec<SearchResult>,
    pub pagination: Pagination,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SearchResult {
    OCR { content: OCRContent },
    Audio { content: AudioContent },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OCRContent {
    pub frame_id: i64,
    pub text: String,
    pub timestamp: DateTime<Utc>,
    pub file_path: String,
    pub offset_index: i32,
    pub app_name: String,
    pub window_name: String,
    pub tags: Vec<String>,
    pub frame: Option<String>, // base64 encoded frame
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AudioContent {
    pub chunk_id: i64,
    pub transcription: String,
    pub timestamp: DateTime<Utc>,
    pub file_path: String,
    pub offset_index: i32,
    pub tags: Vec<String>,
    pub device_name: String,
    pub device_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pagination {
    pub limit: u32,
    pub offset: u32,
    pub total: u64,
}

// Device Models
#[derive(Debug, Serialize, Deserialize)]
pub struct AudioDevice {
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Monitor {
    pub id: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_default: bool,
}

// Health Models
#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub last_frame_timestamp: Option<DateTime<Utc>>,
    pub last_audio_timestamp: Option<DateTime<Utc>>,
    pub last_ui_timestamp: Option<DateTime<Utc>>,
    pub frame_status: String,
    pub audio_status: String,
    pub ui_status: String,
    pub message: String,
    pub verbose_instructions: Option<String>,
}

// Tag Models
#[derive(Debug, Serialize, Deserialize)]
pub struct TagsRequest {
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TagsResponse {
    pub success: bool,
}

// Pipe Models
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PipeInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub config: HashMap<String, serde_json::Value>,
    pub status: PipeStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum PipeStatus {
    Running,
    Stopped,
    Error,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DownloadPipeRequest {
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PipeActionRequest {
    pub pipe_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdatePipeConfigRequest {
    pub pipe_id: String,
    pub config: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PipeResponse {
    pub message: String,
    pub pipe_id: String,
}

// Raw SQL Models
#[derive(Debug, Serialize, Deserialize)]
pub struct RawSqlRequest {
    pub query: String,
}

// Input Control Models
#[derive(Debug, Serialize, Deserialize)]
pub struct InputControlRequest {
    pub action: InputAction,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum InputAction {
    KeyPress { data: String },
    MouseMove { data: MousePosition },
    MouseClick { data: MousePosition },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MousePosition {
    pub x: i32,
    pub y: i32,
}

// Streaming Models
#[derive(Debug, Serialize, Deserialize)]
pub struct StreamFrame {
    pub timestamp: DateTime<Utc>,
    pub devices: Vec<DeviceFrame>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceFrame {
    pub device_id: String,
    pub frame: String, // base64 encoded
    pub metadata: FrameMetadata,
    pub audio: Vec<AudioData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FrameMetadata {
    pub file_path: String,
    pub app_name: String,
    pub window_name: String,
    pub ocr_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AudioData {
    pub device_name: String,
    pub is_input: bool,
    pub transcription: String,
    pub audio_file_path: String,
    pub duration_secs: f64,
    pub start_offset: f64,
}

// Content Addition Models
#[derive(Debug, Serialize, Deserialize)]
pub struct AddContentRequest {
    pub device_name: String,
    pub content: ContentData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContentData {
    pub content_type: String,
    pub data: serde_json::Value,
}

// Video Merge Models
#[derive(Debug, Serialize, Deserialize)]
pub struct MergeVideosRequest {
    pub video_paths: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MergeVideosResponse {
    pub video_path: String,
}

// Generic Success Response
#[derive(Debug, Serialize, Deserialize)]
pub struct SuccessResponse {
    pub success: bool,
    pub message: Option<String>,
}
