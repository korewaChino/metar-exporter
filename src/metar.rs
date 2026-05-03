use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use stable_eyre::eyre::Result;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
// yeah this is not all the API supports, but ill keep it simple
// for my usecase (temps)
#[non_exhaustive]
pub struct Metar {
    pub icao_id: String,
    pub receipt_time: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub obs_time: DateTime<Utc>,
    // temps in Celsius
    pub temp: f32,
    // dew point in Celsius
    pub dewp: f32,
    // wind direction in degrees
    pub wdir: f32,
    // wind speed in knots
    pub wspd: f32,
    // altimeter
    pub altim: f32,
}

pub type MetarResponse = Vec<Metar>;

const BASE_URL: &str = "https://aviationweather.gov/api/data/metar";

pub async fn fetch_metars(client: &Client, icao_ids: &[&str]) -> Result<MetarResponse> {
    let ids = icao_ids.join(",");
    let url = format!("{}?ids={}&format=json", BASE_URL, ids);
    let response = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<MetarResponse>()
        .await?;

    Ok(response)
}
