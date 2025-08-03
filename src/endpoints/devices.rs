use crate::{ScreenpipeClient, models::{AudioDevice, Monitor}, error::Result};

pub async fn list_audio_devices(client: &ScreenpipeClient) -> Result<Vec<AudioDevice>> {
    let url = client.build_url("/audio/list")?;
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn list_monitors(client: &ScreenpipeClient) -> Result<Vec<Monitor>> {
    let url = client.build_url("/vision/list")?;
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}
