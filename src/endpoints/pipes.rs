use crate::{ScreenpipeClient, models::*, error::*};

pub async fn get_pipe_info(client: &ScreenpipeClient, pipe_id: &str) -> Result<PipeInfo> {
    let url = client.build_url(&format!("/pipes/info/{}", pipe_id))?;
    
    let response = client.get_client()
        .get(url)
        .send()
        .await?;

    // Extract status code before consuming the response
    let status_code = response.status().as_u16();
    
    // Check if HTTP request was successful
    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(ScreenpipeError::Api { 
            status: status_code, 
            message: error_text 
        });
    }

    let pipe_response: GetPipeInfoResponse = ScreenpipeClient::handle_response(response).await?;
    
    // Check if API-level request was successful (business logic success)
    if !pipe_response.success {
        return Err(ScreenpipeError::Api { 
            status: status_code, 
            message: "API request failed at application level".to_string()
        });
    }
    
    Ok(pipe_response.data)
}



pub async fn list_pipes(client: &ScreenpipeClient) -> Result<Vec<PipeInfo>> {
    let url = client.build_url("/pipes/list")?;
    
    let response = client.get_client()
        .get(url)
        .send()
        .await?;
    
    // Assuming handle_response already handles the JSON parsing and error checking
    let pipes_response: ListPipesResponse = ScreenpipeClient::handle_response(response).await?;
    
    Ok(pipes_response.data)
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
