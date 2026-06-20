use std::env;

use crate::AHResult;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallCurrent {
    pub dt: f64,
    pub temp: f64,
    pub feels_like: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallPrecip {
    #[serde(rename = "1h")]
    pub one_hour: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCallHour {
    pub dt: f64,
    pub snow: Option<OwmOneCallPrecip>,
    pub rain: Option<OwmOneCallPrecip>,
    pub temp: f64,
    pub feels_like: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OwmOneCall {
    pub current: OwmOneCallCurrent,
    pub hourly: Vec<OwmOneCallHour>,
}

pub async fn fetch() -> AHResult<OwmOneCall> {
    if env::var("WEATHER_USE_MOCK").map_or(false, |s| s == "1") {
        Ok(mock_data())
    } else {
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
