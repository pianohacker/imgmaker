use std::{env, time::Duration};

use crate::AHResult;

use http_cache_reqwest::{Cache, CacheMode, HttpCache, HttpCacheOptions, MokaCache, MokaManager};
use once_cell::sync::OnceCell;
use reqwest_middleware::{reqwest::Client, ClientBuilder, ClientWithMiddleware};
use serde::Deserialize;
use tokio::sync::Mutex;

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
                            mode: CacheMode::IgnoreRules,
                            manager: MokaManager::new(MokaCache::new(100)),
                            options: HttpCacheOptions {
                                max_ttl: Some(Duration::from_mins(10)),
                                ..HttpCacheOptions::default()
                            },
                        }))
                        .build(),
                )
            })
            .lock()
            .await;

        let first_url = format!("https://api.openweathermap.org/data/4.0/onecall/timeline/1h?lat={}&lon={}&appid={}&units=imperial",
                    env!("WEATHER_LAT"),
                    env!("WEATHER_LON"),
                    env!("WEATHER_API_KEY"));
        dbg!(&first_url);
        let mut first_data: OwmOneCall = client
            .execute(client.get(first_url).build()?)
            .await?
            .json()
            .await
            .map_err(|e| anyhow::Error::from(e))?;
        let expected_pages = 48u32.div_ceil(first_data.data.len() as u32);
        let mut i = 1;
        let mut next_url = first_data.next.clone();

        while let Some(next) = next_url {
            dbg!(&next);
            // This comparison is intentionally generous. e.g., for 3 expected pages, fires on the
            // 5th request.
            if i > expected_pages {
                let error = anyhow::anyhow!(
                    "expected {} requests, hit {}, next URL {}",
                    expected_pages,
                    i,
                    next
                );
                dbg!(&error);
                return Err(error);
            }

            let next_data: OwmOneCall = client
                // Manually add the units to the next pointer URL until a bug is fixed
                .execute(client.get(format!("{}&units=imperial", next)).build()?)
                .await?
                .json()
                .await
                .map_err(|e| anyhow::Error::from(e))?;
            first_data.data.extend(next_data.data.into_iter());
            next_url = next_data.next.clone();
            i += 1;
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
