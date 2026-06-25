use std::{env, sync::Mutex};

use crate::AHResult;

use http_cache_reqwest::{Cache, CacheMode, HttpCache, HttpCacheOptions, MokaCache, MokaManager};
use once_cell::sync::OnceCell;
use reqwest_middleware::{reqwest::Client, ClientBuilder, ClientWithMiddleware};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallPrecip {
    #[serde(rename = "1h")]
    pub one_hour: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallEntry {
    pub dt: f64,
    pub snow: Option<OwmOneCallPrecip>,
    pub rain: Option<OwmOneCallPrecip>,
    pub temp: f64,
    pub feels_like: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCall {
    pub data: Vec<OwmOneCallEntry>,
    pub next: Option<String>,
}

pub async fn fetch() -> AHResult<OwmOneCall> {
    if env::var("WEATHER_USE_MOCK").map_or(false, |s| s == "1") {
        Ok(mock_data())
    } else {
        static CLIENT_INSTANCE: OnceCell<Mutex<ClientWithMiddleware>> = OnceCell::new();

        let client = CLIENT_INSTANCE
            .get_or_init(|| {
                Mutex::new(
                    ClientBuilder::new(Client::new())
                        .with(Cache(HttpCache {
                            mode: CacheMode::Default,
                            manager: MokaManager::new(MokaCache::new(100)),
                            options: HttpCacheOptions::default(),
                        }))
                        .build(),
                )
            })
            .lock()
            .unwrap();

        let first_response = client.execute(
            client.get(
                format!("https://api.openweathermap.org/data/4.0/onecall/timeline/1h?lat={}&lon={}&appid={}&units=imperial",
                    env!("WEATHER_LAT"),
                    env!("WEATHER_LON"),
                    env!("WEATHER_API_KEY"))
            ).build()?
        ).await?;

        dbg!(&first_response.headers());

        let mut first_data: OwmOneCall = first_response
            .json()
            .await
            .map_err(|e| anyhow::Error::from(e))?;
        let mut next_url = first_data.next.clone();

        while let Some(next) = next_url {
            let next_response = client
                .execute(client.get(format!("{}&units=imperial", next)).build()?)
                .await?;

            dbg!(&next_response.headers());

            let next_data: OwmOneCall = next_response
                .json()
                .await
                .map_err(|e| anyhow::Error::from(e))?;
            first_data.data.extend(next_data.data.into_iter());
            next_url = next_data.next.clone();
        }

        Ok(first_data)
    }
}

pub fn mock_data() -> OwmOneCall {
    eprintln!("MOCKED https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&appid={}&units=imperial&exclude=minutely",
	env!("WEATHER_LAT"),
	env!("WEATHER_LON"),
	env!("WEATHER_API_KEY"));

    return serde_json::from_str(include_str!("mock-data.json")).unwrap();
}
