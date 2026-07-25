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
        200 => Some('\u{e371}'), // thunderstorm with light rain - nf-weather-raindrop
        201 => Some('\u{e371}'), // thunderstorm with rain - nf-weather-raindrop
        202 => Some('\u{e371}'), // thunderstorm with heavy rain - nf-weather-raindrop
        210 => Some('\u{e315}'), // light thunderstorm - nf-md-lightning_bolt
        211 => Some('\u{e315}'), // thunderstorm - nf-md-lightning_bolt
        212 => Some('\u{e315}'), // heavy thunderstorm - nf-md-lightning_bolt
        221 => Some('\u{e315}'), // ragged thunderstorm - nf-md-lightning_bolt
        230 => Some('\u{e371}'), // thunderstorm with light drizzle - nf-weather-raindrop
        231 => Some('\u{e371}'), // thunderstorm with drizzle - nf-weather-raindrop
        232 => Some('\u{e371}'), // thunderstorm with heavy drizzle - nf-weather-raindrop
        300 => Some('\u{e371}'), // light intensity drizzle - nf-weather-raindrop
        301 => Some('\u{e371}'), // drizzle - nf-weather-raindrop
        302 => Some('\u{f1503}'), // heavy intensity drizzle - nf-md-water_alert_outline
        310 => Some('\u{e371}'), // light intensity drizzle rain - nf-weather-raindrop
        311 => Some('\u{e371}'), // drizzle rain - nf-weather-raindrop
        312 => Some('\u{f1503}'), // heavy intensity drizzle rain - nf-md-water_alert_outline
        313 => Some('\u{f1503}'), // shower rain and drizzle - nf-md-water_alert_outline
        314 => Some('\u{f1503}'), // heavy shower rain and drizzle - nf-md-water_alert_outline
        321 => Some('\u{e371}'), // shower drizzle - nf-weather-raindrop
        500 => Some('\u{e371}'), // light rain - nf-weather-raindrop
        501 => Some('\u{e371}'), // moderate rain - nf-weather-raindrop
        502 => Some('\u{f1503}'), // heavy intensity rain - nf-md-water_alert_outline
        503 => Some('\u{f1503}'), // very heavy rain - nf-md-water_alert_outline
        504 => Some('\u{f1503}'), // extreme rain - nf-md-water_alert_outline
        511 => Some('\u{f12cb}'), // freezing rain - nf-md-snowflake_melt
        520 => Some('\u{e371}'), // light intensity shower rain - nf-weather-raindrop
        521 => Some('\u{e371}'), // shower rain - nf-weather-raindrop
        522 => Some('\u{f1503}'), // heavy intensity shower rain - nf-md-water_alert_outline
        531 => Some('\u{f1503}'), // ragged shower rain - nf-md-water_alert_outline
        600 => Some('\u{f0717}'), // light snow - nf-md-snowflake
        601 => Some('\u{f0717}'), // snow - nf-md-snowflake
        602 => Some('\u{f0717}'), // heavy snow - nf-md-snowflake
        611 => Some('\u{f0717}'), // sleet - nf-md-snowflake
        612 => Some('\u{f0717}'), // light shower sleet - nf-md-snowflake
        613 => Some('\u{f0717}'), // shower sleet - nf-md-weather_snowy_rainy
        615 => Some('\u{f12cb}'), // light rain and snow - nf-md-snowflake_melt
        616 => Some('\u{f12cb}'), // rain and snow - nf-md-snowflake_melt
        620 => Some('\u{f12cb}'), // light shower snow - nf-md-snowflake_melt
        621 => Some('\u{f12cb}'), // shower snow - nf-md-snowflake_melt
        622 => Some('\u{f12cb}'), // heavy shower snow - nf-md-snowflake_melt
        701 => Some('\u{f0205}'), // mist - nf-md-exclamation
        711 => Some('\u{f0205}'), // smoke - nf-md-exclamation
        721 => Some('\u{f0205}'), // haze - nf-md-exclamation
        731 => Some('\u{f0205}'), // sand/dust whirls - nf-md-exclamation
        741 => Some('\u{f0205}'), // fog - nf-md-exclamation
        751 => Some('\u{f0205}'), // sand - nf-md-exclamation
        761 => Some('\u{f0205}'), // dust - nf-md-exclamation
        762 => Some('\u{f0205}'), // volcanic ash - nf-md-exclamation
        771 => Some('\u{f0205}'), // squalls - nf-md-exclamation
        781 => Some('\u{f0205}'), // tornado - nf-md-exclamation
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
