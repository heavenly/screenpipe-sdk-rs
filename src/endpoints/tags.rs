use crate::{ScreenpipeClient, models::{TagsRequest, TagsResponse}, error::Result};

pub async fn add_tags(client: &ScreenpipeClient, content_type: &str, id: &str, request: TagsRequest) -> Result<TagsResponse> {
    let url = client.build_url(&format!("/tags/{}/{}", content_type, id))?;
    let response = client.get_client()
        .post(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}

pub async fn remove_tags(client: &ScreenpipeClient, content_type: &str, id: &str, request: TagsRequest) -> Result<TagsResponse> {
    let url = client.build_url(&format!("/tags/{}/{}", content_type, id))?;
    let response = client.get_client()
        .delete(url)
        .json(&request)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}
