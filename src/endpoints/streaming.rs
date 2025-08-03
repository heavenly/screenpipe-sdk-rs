use crate::{ScreenpipeClient, models::StreamFrame, error::Result};
use chrono::{DateTime, Utc};
use futures::stream::{Stream, StreamExt};
use serde_json;

pub async fn stream_frames(
    client: &ScreenpipeClient, 
    start_time: Option<DateTime<Utc>>, 
    end_time: Option<DateTime<Utc>>
) -> Result<impl Stream<Item = Result<StreamFrame>>> {
    let mut url = client.build_url("/stream/frames")?;
    
    // Add query parameters
    {
        let mut query_pairs = url.query_pairs_mut();
        if let Some(start) = start_time {
            query_pairs.append_pair("start_time", &start.to_rfc3339());
        }
        if let Some(end) = end_time {
            query_pairs.append_pair("end_time", &end.to_rfc3339());
        }
    }

    let response = client.get_client()
        .get(url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(crate::error::ScreenpipeError::Api {
            status: response.status().as_u16(),
            message: "Failed to start stream".to_string(),
        });
    }

    let stream = response.bytes_stream().map(|item| {
        match item {
            Ok(bytes) => {
                // Parse SSE data
                let data = String::from_utf8_lossy(&bytes);
                for line in data.lines() {
                    if line.starts_with("data: ") {
                        let json_data = &line[6..]; // Remove "data: " prefix
                        match serde_json::from_str::<StreamFrame>(json_data) {
                            Ok(frame) => return Ok(frame),
                            Err(e) => return Err(crate::error::ScreenpipeError::Json(e)),
                        }
                    }
                }
                Err(crate::error::ScreenpipeError::Server("Invalid SSE data".to_string()))
            }
            Err(e) => Err(crate::error::ScreenpipeError::Http(e)),
        }
    });

    Ok(stream)
}
