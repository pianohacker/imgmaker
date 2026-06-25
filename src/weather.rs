use std::{env, sync::Mutex};

use crate::AHResult;

use http_cache_reqwest::{CACacheManager, Cache, CacheMode, HttpCache, HttpCacheOptions};
use once_cell::sync::OnceCell;
use reqwest::{Client, ClientBuilder};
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
}

pub async fn fetch() -> AHResult<OwmOneCall> {
    if env::var("WEATHER_USE_MOCK").map_or(false, |s| s == "1") {
        Ok(mock_data())
    } else {
        static CLIENT_INSTANCE: OnceCell<Mutex<reqwest::Client>> = OnceCell::new();

        let client = CLIENT_INSTANCE
            .get_or_init(|| {
                ClientBuilder::new()
                    .with(Cache(HttpCache {
                        mode: CacheMode::Default,
                        manager: CACacheManager::default(),
                        options: HttpCacheOptions::default(),
                    }))
                    .build();
            })
            .lock()
            .unwrap();

        reqwest::get(
format!("https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&appid={}&units=imperial&exclude=minutely,daily",
	env!("WEATHER_LAT"),
	env!("WEATHER_LON"),
	env!("WEATHER_API_KEY"))).await?.json().await.map_err(|e| e.into())
    }
}

pub fn mock_data() -> OwmOneCall {
    eprintln!("MOCKED https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&appid={}&units=imperial&exclude=minutely",
	env!("WEATHER_LAT"),
	env!("WEATHER_LON"),
	env!("WEATHER_API_KEY"));

    return serde_json::from_str(include_str!("mock-data.json")).unwrap();
}
