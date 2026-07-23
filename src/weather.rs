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
pub struct OwmOneCallWeather {
    pub id: usize,
    pub description: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallEntry {
    pub dt: f64,
    pub snow: Option<OwmOneCallPrecip>,
    pub rain: Option<OwmOneCallPrecip>,
    pub temp: f64,
    pub feels_like: f64,
    pub weather: Vec<OwmOneCallWeather>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCall {
    pub data: Vec<OwmOneCallEntry>,
    pub next: Option<String>,
}

pub fn weather_nf_icon(id: usize) -> Option<char> {
    match id {
        200 => Some('\u{f067e}'), // thunderstorm with light rain - nf-md-weather_lightning_rainy
        201 => Some('\u{f067e}'), // thunderstorm with rain - nf-md-weather_lightning_rainy
        202 => Some('\u{f067e}'), // thunderstorm with heavy rain - nf-md-weather_lightning_rainy
        210 => Some('\u{f0593}'), // light thunderstorm - nf-md-weather_lightning
        211 => Some('\u{f0593}'), // thunderstorm - nf-md-weather_lightning
        212 => Some('\u{f0593}'), // heavy thunderstorm - nf-md-weather_lightning
        221 => Some('\u{f0593}'), // ragged thunderstorm - nf-md-weather_lightning
        230 => Some('\u{f067e}'), // thunderstorm with light drizzle - nf-md-weather_lightning_rainy
        231 => Some('\u{f067e}'), // thunderstorm with drizzle - nf-md-weather_lightning_rainy
        232 => Some('\u{f067e}'), // thunderstorm with heavy drizzle - nf-md-weather_lightning_rainy
        300 => Some('\u{f0f33}'), // light intensity drizzle - nf-md-weather_partly_rainy
        301 => Some('\u{f0f33}'), // drizzle - nf-md-weather_partly_rainy
        302 => Some('\u{f0596}'), // heavy intensity drizzle - nf-md-weather_pouring
        310 => Some('\u{f0f33}'), // light intensity drizzle rain - nf-md-weather_partly_rainy
        311 => Some('\u{f0f33}'), // drizzle rain - nf-md-weather_partly_rainy
        312 => Some('\u{f0596}'), // heavy intensity drizzle rain - nf-md-weather_pouring
        313 => Some('\u{f0596}'), // shower rain and drizzle - nf-md-weather_pouring
        314 => Some('\u{f0596}'), // heavy shower rain and drizzle - nf-md-weather_pouring
        321 => Some('\u{f0f33}'), // shower drizzle - nf-md-weather_partly_rainy
        500 => Some('\u{f0f33}'), // light rain - nf-md-weather_partly_rainy
        501 => Some('\u{f0597}'), // moderate rain - nf-md-weather_rainy
        502 => Some('\u{f0596}'), // heavy intensity rain - nf-md-weather_pouring
        503 => Some('\u{f0596}'), // very heavy rain - nf-md-weather_pouring
        504 => Some('\u{f0596}'), // extreme rain - nf-md-weather_pouring
        511 => Some('\u{f067f}'), // freezing rain - nf-md-weather_snowy_rainy
        520 => Some('\u{f0f33}'), // light intensity shower rain - nf-md-weather_partly_rainy
        521 => Some('\u{f0597}'), // shower rain - nf-md-weather_rainy
        522 => Some('\u{f0596}'), // heavy intensity shower rain - nf-md-weather_pouring
        531 => Some('\u{f0596}'), // ragged shower rain - nf-md-weather_pouring
        600 => Some('\u{f0f34}'), // light snow - nf-md-weather_partly_snowy
        601 => Some('\u{f0598}'), // snow - nf-md-weather_snowy
        602 => Some('\u{f0f36}'), // heavy snow - nf-md-weather_snowy_heavy
        611 => Some('\u{f0f34}'), // sleet - nf-md-weather_partly_snowy
        612 => Some('\u{f067f}'), // light shower sleet - nf-md-weather_partly_snowy
        613 => Some('\u{f067f}'), // shower sleet - nf-md-weather_snowy_rainy
        615 => Some('\u{f0f35}'), // light rain and snow - nf-md-weather_partly_snowy_rainy
        616 => Some('\u{f067f}'), // rain and snow - nf-md-weather_snowy_rainy
        620 => Some('\u{f0f34}'), // light shower snow - nf-md-weather_partly_snowy
        621 => Some('\u{f067f}'), // shower snow - nf-md-weather_snowy_rainy
        622 => Some('\u{f067f}'), // heavy shower snow - nf-md-weather_snowy_rainy
        701 => Some('\u{f0f2f}'), // mist - nf-md-weather_cloudy_alert
        711 => Some('\u{f0f2f}'), // smoke - nf-md-weather_cloudy_alert
        721 => Some('\u{f0f2f}'), // haze - nf-md-weather_cloudy_alert
        731 => Some('\u{f0f2f}'), // sand/dust whirls - nf-md-weather_cloudy_alert
        741 => Some('\u{f0f2f}'), // fog - nf-md-weather_cloudy_alert
        751 => Some('\u{f0f2f}'), // sand - nf-md-weather_cloudy_alert
        761 => Some('\u{f0f2f}'), // dust - nf-md-weather_cloudy_alert
        762 => Some('\u{f0f2f}'), // volcanic ash - nf-md-weather_cloudy_alert
        771 => Some('\u{f0f2f}'), // squalls - nf-md-weather_cloudy_alert
        781 => Some('\u{f0f2f}'), // tornado - nf-md-weather_cloudy_alert
        _ => None
    }
}

pub fn weather_description(id: usize) -> Option<&'static str> {
    match id {
        200 => Some("lt. t'storm"), // thunderstorm with light rain
        201 => Some("t'storm"), // thunderstorm with rain
        202 => Some("t'storm"), // thunderstorm with heavy rain
        210 => Some("lt. t'storm"), // light thunderstorm
        211 => Some("t'storm"), // thunderstorm
        212 => Some("hvy. t'storm"), // heavy thunderstorm
        221 => Some("hvy. t'storm"), // ragged thunderstorm
        230 => Some("lt. t'storm"), // thunderstorm with light drizzle
        231 => Some("t'storm"), // thunderstorm with drizzle
        232 => Some("hvy. t'storm"), // thunderstorm with heavy drizzle
        300 => Some("lt. drizzle"), // light intensity drizzle
        301 => Some("drizzle"), // drizzle
        302 => Some("hvy. drizzle"), // heavy intensity drizzle
        310 => Some("lt. drizzle"), // light intensity drizzle rain
        311 => Some("drizzle"), // drizzle rain
        312 => Some("hvy. drizzle"), // heavy intensity drizzle rain
        313 => Some("rain"), // shower rain and drizzle
        314 => Some("hvy. rain"), // heavy shower rain and drizzle
        321 => Some("drizzle"), // shower drizzle
        500 => Some("lt. rain"), // light rain
        501 => Some("rain"), // moderate rain
        502 => Some("hvy. rain"), // heavy intensity rain
        503 => Some("downpour"), // very heavy rain
        504 => Some("downpour"), // extreme rain
        511 => Some("frz. rain"), // freezing rain
        520 => Some("lt. rain"), // light intensity shower rain
        521 => Some("rain"), // shower rain
        522 => Some("hvy. rain"), // heavy intensity shower rain
        531 => Some("downpour"), // ragged shower rain
        600 => Some("lt. snow"), // light snow
        601 => Some("snow"), // snow
        602 => Some("hvy. snow"), // heavy snow
        611 => Some("sleet"), // sleet
        612 => Some("lt. sleet"), // light shower sleet
        613 => Some("sleet"), // shower sleet
        615 => Some("lt. snow"), // light rain and snow
        616 => Some("snow"), // rain and snow
        620 => Some("lt. snow"), // light shower snow
        621 => Some("snow"), // shower snow
        622 => Some("hvy. snow"), // heavy shower snow
        701 => Some("mist"), // mist
        711 => Some("smoke"), // smoke
        721 => Some("haze"), // haze
        731 => Some("whirls"), // sand/dust whirls
        741 => Some("fog"), // fog
        751 => Some("sand"), // sand
        761 => Some("dust"), // dust
        762 => Some("ash"), // volcanic ash
        771 => Some("squalls"), // squalls
        781 => Some("tornado"), // tornado
        800 => None, // clear sky
        801 => None, // few clouds: 11-25%
        802 => None, // scattered clouds: 25-50%
        803 => None, // broken clouds: 51-84%
        804 => Some("hvy. clouds"), // overcast clouds: 85-100%
        _ => None,
    }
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
