use crate::{ScreenpipeClient, models::HealthResponse, error::Result};

pub async fn get_health(client: &ScreenpipeClient) -> Result<HealthResponse> {
    let url = client.build_url("/health")?;
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}
