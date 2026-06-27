use std::{cell::RefCell, env, time::Duration};

use crate::AHResult;

use once_cell::sync::OnceCell;
use serde::Deserialize;
use tokio::{sync::Mutex, time::Instant};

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
        static SAVED_DATA: OnceCell<Mutex<RefCell<Option<(Instant, OwmOneCall)>>>> =
            OnceCell::new();

        let saved_data_cell = SAVED_DATA
            .get_or_init(|| Mutex::new(RefCell::new(None)))
            .lock()
            .await;

        if let ref saved_data_ref  = saved_data_cell
            .borrow()
            .as_ref()
            && let Some((timestamp, data)) = saved_data_ref
            && 
                Instant::now().duration_since(*timestamp) < Duration::from_mins(10)
        {
            eprintln!("Returning cached response from {:?}", timestamp);
            return Ok(data.clone());
        }

        let first_url = format!("https://api.openweathermap.org/data/4.0/onecall/timeline/1h?lat={}&lon={}&appid={}&units=imperial",
                    env!("WEATHER_LAT"),
                    env!("WEATHER_LON"),
                    env!("WEATHER_API_KEY"));
        dbg!(&first_url);
        let mut first_data: OwmOneCall = reqwest::get(first_url)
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

            let next_data: OwmOneCall = reqwest
                // Manually add the units to the next pointer URL until a bug is fixed
                ::get(format!("{}&units=imperial", next))
                .await?
                .json()
                .await
                .map_err(|e| anyhow::Error::from(e))?;
            first_data.data.extend(next_data.data.into_iter());
            next_url = next_data.next.clone();
            i += 1;
        }

        *saved_data_cell.borrow_mut() = Some((Instant::now(), first_data.clone()));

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
