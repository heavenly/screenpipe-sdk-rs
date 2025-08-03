use crate::{ScreenpipeClient, models::*, error::Result};

pub async fn get_pipe_info(client: &ScreenpipeClient, pipe_id: &str) -> Result<PipeInfo> {
    let url = client.build_url(&format!("/pipes/info/{}", pipe_id))?;
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn list_pipes(client: &ScreenpipeClient) -> Result<Vec<PipeInfo>> {
    let url = client.build_url("/pipes/list")?;
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn download_pipe(client: &ScreenpipeClient, request: DownloadPipeRequest) -> Result<PipeResponse> {
    let url = client.build_url("/pipes/download")?;
    let response = client.get_client()
        .post(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn enable_pipe(client: &ScreenpipeClient, request: PipeActionRequest) -> Result<PipeResponse> {
    let url = client.build_url("/pipes/enable")?;
    let response = client.get_client()
        .post(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn disable_pipe(client: &ScreenpipeClient, request: PipeActionRequest) -> Result<PipeResponse> {
    let url = client.build_url("/pipes/disable")?;
    let response = client.get_client()
        .post(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn update_pipe_config(client: &ScreenpipeClient, request: UpdatePipeConfigRequest) -> Result<PipeResponse> {
    let url = client.build_url("/pipes/update")?;
    let response = client.get_client()
        .post(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}
