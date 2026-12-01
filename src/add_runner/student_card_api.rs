use reqwest::header::{ACCEPT, CONTENT_TYPE};
use serde::{ Serialize, Deserialize};
use std::env;

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: usize,
}

async fn get_api_token(token_url: String, client_id: String, client_secret: String) -> Result<String, reqwest::Error> {
    let client = reqwest::Client::new();
    let response: TokenResponse = client
        .post(token_url)
        .basic_auth(client_id, Some(client_secret))
        .form(&[("grant_type", "client_credentials")])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(response.access_token)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RequestBody {
    serial_nr: String,
    card_app_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct APIResponse {
    pub user_name: String, // r-nummer
    pub first_name: String,
    pub last_name: String,
    // more_unified_uid: String, // q-nummer
}

pub async fn student_from_card(serial_nr: &str, card_id: &str) -> Result<APIResponse, reqwest::Error> {
    let client_id = env::var("CLIENT_ID").expect("CLIENT_ID is not configured as enviroment variable.");
    let client_secret = env::var("CLIENT_SECRET").expect("CLIENT_SECRET is not configured as enviroment variable.");
    let token_url = env::var("TOKEN_URL").expect("TOKEN_URL is not configured as enviroment variable.");
    let api_endpoint = env::var("API_ENDPOINT").expect("API_ENDPOINT is not configured as enviroment variable.");

    let token = get_api_token(token_url, client_id, client_secret).await?;

    let body = RequestBody {
        serial_nr: serial_nr.to_string(),
        card_app_id: card_id.to_string(),
    };

    let client = reqwest::Client::new();
    let response: APIResponse = client
        .post(api_endpoint)
        .header(CONTENT_TYPE, "application/json")
        .header(ACCEPT, "*/*")
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(response)
}