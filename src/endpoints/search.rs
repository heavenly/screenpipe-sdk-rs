use crate::{ScreenpipeClient, models::{SearchRequest, SearchResponse}, error::Result};

pub async fn search_content(client: &ScreenpipeClient, params: SearchRequest) -> Result<SearchResponse> {
    let url = client.build_url("/search")?;
    let response = client.get_client()
        .get(url)
        .query(&params)
        .send()
        .await?;
    
    ScreenpipeClient::handle_response(response).await
}
