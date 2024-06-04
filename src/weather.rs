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
format!("https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&appid={}&units=imperial&exclude=minutely",
	env!("WEATHER_LAT"),
	env!("WEATHER_LON"),
	env!("WEATHER_API_KEY"))).await?.json().await.map_err(|e| e.into())
    }
}

pub fn mock_data() -> OwmOneCall {
    eprintln!("https://api.openweathermap.org/data/3.0/onecall?lat={}&lon={}&appid={}&units=imperial&exclude=minutely",
	env!("WEATHER_LAT"),
	env!("WEATHER_LON"),
	env!("WEATHER_API_KEY"));

    return serde_json::from_str(
        r#"
{
  "lat": 39,
  "lon": 104,
  "timezone": "America/Denver",
  "timezone_offset": -21600,
  "current": {
    "dt": 1711091468,
    "sunrise": 1711112391,
    "sunset": 1711156478,
    "temp": 43.43,
    "feels_like": 36.52,
    "pressure": 1016,
    "humidity": 57,
    "dew_point": 29.55,
    "uvi": 0,
    "clouds": 0,
    "visibility": 10000,
    "wind_speed": 14,
    "wind_deg": 0,
    "wind_gust": 17,
    "weather": [
      {
        "id": 800,
        "main": "Clear",
        "description": "clear sky",
        "icon": "01n"
      }
    ]
  },
  "hourly": [
    {
      "dt": 1711090800,
      "temp": 43.43,
      "feels_like": 38.23,
      "pressure": 1016,
      "humidity": 57,
      "dew_point": 29.55,
      "uvi": 0,
      "clouds": 0,
      "visibility": 10000,
      "wind_speed": 9.19,
      "wind_deg": 261,
      "wind_gust": 9.71,
      "rain": {"1h": 1.0},
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01n"
        }
      ],
      "pop": 0.08
    },
    {
      "dt": 1711094400,
      "temp": 43.23,
      "feels_like": 37.99,
      "pressure": 1016,
      "humidity": 56,
      "dew_point": 29.01,
      "uvi": 0,
      "clouds": 5,
      "visibility": 10000,
      "wind_speed": 9.17,
      "wind_deg": 255,
      "wind_gust": 9.4,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01n"
        }
      ],
      "pop": 0.04
    },
    {
      "dt": 1711098000,
      "temp": 42.62,
      "feels_like": 36.91,
      "pressure": 1016,
      "humidity": 56,
      "dew_point": 28.51,
      "uvi": 0,
      "clouds": 6,
      "visibility": 10000,
      "wind_speed": 9.93,
      "wind_deg": 250,
      "wind_gust": 9.89,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01n"
        }
      ],
      "pop": 0.04
    },
    {
      "dt": 1711101600,
      "temp": 41.29,
      "feels_like": 36.97,
      "pressure": 1016,
      "humidity": 59,
      "dew_point": 28.53,
      "uvi": 0,
      "clouds": 7,
      "visibility": 10000,
      "wind_speed": 6.53,
      "wind_deg": 260,
      "wind_gust": 6.26,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711105200,
      "temp": 39.27,
      "feels_like": 36.63,
      "pressure": 1017,
      "humidity": 61,
      "dew_point": 27.55,
      "uvi": 0,
      "clouds": 8,
      "visibility": 10000,
      "wind_speed": 3.85,
      "wind_deg": 295,
      "wind_gust": 3.8,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711108800,
      "temp": 36.64,
      "feels_like": 36.64,
      "pressure": 1018,
      "humidity": 66,
      "dew_point": 24.94,
      "uvi": 0,
      "clouds": 23,
      "visibility": 10000,
      "wind_speed": 2.06,
      "wind_deg": 263,
      "wind_gust": 1.81,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711112400,
      "temp": 36.59,
      "feels_like": 33.58,
      "pressure": 1019,
      "humidity": 65,
      "dew_point": 24.37,
      "uvi": 0,
      "clouds": 51,
      "visibility": 10000,
      "wind_speed": 3.8,
      "wind_deg": 209,
      "wind_gust": 3.6,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711116000,
      "temp": 40.05,
      "feels_like": 37.98,
      "pressure": 1019,
      "humidity": 60,
      "dew_point": 25.97,
      "uvi": 0.37,
      "clouds": 41,
      "visibility": 10000,
      "wind_speed": 3.4,
      "wind_deg": 184,
      "wind_gust": 4.99,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711119600,
      "temp": 43.95,
      "feels_like": 41.63,
      "pressure": 1018,
      "humidity": 51,
      "dew_point": 25.68,
      "uvi": 1.19,
      "clouds": 31,
      "visibility": 10000,
      "wind_speed": 4.32,
      "wind_deg": 122,
      "wind_gust": 5.17,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711123200,
      "temp": 47.23,
      "feels_like": 44.64,
      "pressure": 1017,
      "humidity": 45,
      "dew_point": 25.54,
      "uvi": 2.54,
      "clouds": 28,
      "visibility": 10000,
      "wind_speed": 5.53,
      "wind_deg": 87,
      "wind_gust": 4.03,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711126800,
      "temp": 50.09,
      "feels_like": 46.72,
      "pressure": 1017,
      "humidity": 41,
      "dew_point": 26.02,
      "uvi": 4.18,
      "clouds": 26,
      "visibility": 10000,
      "wind_speed": 6.69,
      "wind_deg": 82,
      "wind_gust": 4.25,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711130400,
      "temp": 52.2,
      "feels_like": 48.96,
      "pressure": 1015,
      "humidity": 39,
      "dew_point": 26.49,
      "uvi": 5.46,
      "clouds": 24,
      "visibility": 10000,
      "wind_speed": 7.78,
      "wind_deg": 87,
      "wind_gust": 5.82,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711134000,
      "temp": 54.43,
      "feels_like": 51.22,
      "pressure": 1014,
      "humidity": 35,
      "dew_point": 26.4,
      "uvi": 5.88,
      "clouds": 20,
      "visibility": 10000,
      "wind_speed": 7.67,
      "wind_deg": 91,
      "wind_gust": 6.93,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711137600,
      "temp": 56.39,
      "feels_like": 53.19,
      "pressure": 1013,
      "humidity": 31,
      "dew_point": 24.94,
      "uvi": 5.36,
      "clouds": 18,
      "visibility": 10000,
      "wind_speed": 6.55,
      "wind_deg": 86,
      "wind_gust": 8.52,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711141200,
      "temp": 58.08,
      "feels_like": 54.81,
      "pressure": 1012,
      "humidity": 26,
      "dew_point": 21.96,
      "uvi": 4.15,
      "clouds": 21,
      "visibility": 10000,
      "wind_speed": 4.94,
      "wind_deg": 63,
      "wind_gust": 13.42,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711144800,
      "temp": 58.39,
      "feels_like": 55.06,
      "pressure": 1011,
      "humidity": 24,
      "dew_point": 20.57,
      "uvi": 2.42,
      "clouds": 35,
      "visibility": 10000,
      "wind_speed": 4.81,
      "wind_deg": 350,
      "wind_gust": 14.12,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711148400,
      "temp": 57.97,
      "feels_like": 54.7,
      "pressure": 1011,
      "humidity": 26,
      "dew_point": 21.9,
      "uvi": 1.05,
      "clouds": 48,
      "visibility": 10000,
      "wind_speed": 8.19,
      "wind_deg": 319,
      "wind_gust": 15.01,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711152000,
      "temp": 56.82,
      "feels_like": 53.71,
      "pressure": 1010,
      "humidity": 32,
      "dew_point": 25.88,
      "uvi": 0.34,
      "clouds": 57,
      "visibility": 10000,
      "wind_speed": 6.55,
      "wind_deg": 336,
      "wind_gust": 12.97,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711155600,
      "temp": 50.83,
      "feels_like": 47.73,
      "pressure": 1011,
      "humidity": 45,
      "dew_point": 28.62,
      "uvi": 0,
      "clouds": 89,
      "visibility": 10000,
      "wind_speed": 2.98,
      "wind_deg": 44,
      "wind_gust": 3.8,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711159200,
      "temp": 47.61,
      "feels_like": 47.61,
      "pressure": 1012,
      "humidity": 49,
      "dew_point": 27.99,
      "uvi": 0,
      "clouds": 94,
      "visibility": 10000,
      "wind_speed": 2.51,
      "wind_deg": 265,
      "wind_gust": 2.46,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711162800,
      "temp": 47.55,
      "feels_like": 45.79,
      "pressure": 1013,
      "humidity": 48,
      "dew_point": 27.5,
      "uvi": 0,
      "clouds": 96,
      "visibility": 10000,
      "wind_speed": 4.34,
      "wind_deg": 274,
      "wind_gust": 4.05,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711166400,
      "temp": 46.67,
      "feels_like": 44.22,
      "pressure": 1013,
      "humidity": 47,
      "dew_point": 26.02,
      "uvi": 0,
      "clouds": 97,
      "visibility": 10000,
      "wind_speed": 5.12,
      "wind_deg": 275,
      "wind_gust": 4.7,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711170000,
      "temp": 46.51,
      "feels_like": 43.88,
      "pressure": 1012,
      "humidity": 45,
      "dew_point": 24.94,
      "uvi": 0,
      "clouds": 98,
      "visibility": 10000,
      "wind_speed": 5.37,
      "wind_deg": 265,
      "wind_gust": 4.72,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711173600,
      "temp": 46.76,
      "feels_like": 44.47,
      "pressure": 1011,
      "humidity": 44,
      "dew_point": 24.44,
      "uvi": 0,
      "clouds": 98,
      "visibility": 10000,
      "wind_speed": 4.9,
      "wind_deg": 257,
      "wind_gust": 4.27,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711177200,
      "temp": 45.61,
      "feels_like": 43.18,
      "pressure": 1011,
      "humidity": 45,
      "dew_point": 23.9,
      "uvi": 0,
      "clouds": 100,
      "visibility": 10000,
      "wind_speed": 4.83,
      "wind_deg": 261,
      "wind_gust": 4.25,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711180800,
      "temp": 45.21,
      "feels_like": 42.8,
      "pressure": 1010,
      "humidity": 44,
      "dew_point": 23.31,
      "uvi": 0,
      "clouds": 100,
      "visibility": 10000,
      "wind_speed": 4.7,
      "wind_deg": 279,
      "wind_gust": 4.25,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711184400,
      "temp": 43.29,
      "feels_like": 43.29,
      "pressure": 1009,
      "humidity": 49,
      "dew_point": 23.9,
      "uvi": 0,
      "clouds": 99,
      "visibility": 10000,
      "wind_speed": 1.68,
      "wind_deg": 252,
      "wind_gust": 1.34,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711188000,
      "temp": 41.86,
      "feels_like": 39.11,
      "pressure": 1009,
      "humidity": 49,
      "dew_point": 23.02,
      "uvi": 0,
      "clouds": 77,
      "visibility": 10000,
      "wind_speed": 4.43,
      "wind_deg": 260,
      "wind_gust": 4.05,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711191600,
      "temp": 41.04,
      "feels_like": 39.29,
      "pressure": 1009,
      "humidity": 53,
      "dew_point": 23.56,
      "uvi": 0,
      "clouds": 81,
      "visibility": 10000,
      "wind_speed": 3.22,
      "wind_deg": 243,
      "wind_gust": 3.15,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711195200,
      "temp": 40.77,
      "feels_like": 40.77,
      "pressure": 1009,
      "humidity": 54,
      "dew_point": 23.88,
      "uvi": 0,
      "clouds": 77,
      "visibility": 10000,
      "wind_speed": 2.93,
      "wind_deg": 184,
      "wind_gust": 3.4,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711198800,
      "temp": 40.26,
      "feels_like": 40.26,
      "pressure": 1009,
      "humidity": 56,
      "dew_point": 24.4,
      "uvi": 0,
      "clouds": 7,
      "visibility": 10000,
      "wind_speed": 2.64,
      "wind_deg": 159,
      "wind_gust": 3.44,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711202400,
      "temp": 43.47,
      "feels_like": 42.3,
      "pressure": 1009,
      "humidity": 56,
      "dew_point": 27.66,
      "uvi": 0.38,
      "clouds": 8,
      "visibility": 10000,
      "wind_speed": 3,
      "wind_deg": 123,
      "wind_gust": 3.83,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711206000,
      "temp": 46.69,
      "feels_like": 44.28,
      "pressure": 1008,
      "humidity": 51,
      "dew_point": 28.02,
      "uvi": 1.19,
      "clouds": 7,
      "visibility": 10000,
      "wind_speed": 5.08,
      "wind_deg": 97,
      "wind_gust": 7.25,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711209600,
      "temp": 50.47,
      "feels_like": 47.34,
      "pressure": 1007,
      "humidity": 45,
      "dew_point": 28.54,
      "uvi": 2.58,
      "clouds": 5,
      "visibility": 10000,
      "wind_speed": 5.7,
      "wind_deg": 120,
      "wind_gust": 6.76,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711213200,
      "temp": 53.37,
      "feels_like": 50.23,
      "pressure": 1005,
      "humidity": 39,
      "dew_point": 27.84,
      "uvi": 4.2,
      "clouds": 5,
      "visibility": 10000,
      "wind_speed": 8.7,
      "wind_deg": 128,
      "wind_gust": 10.31,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711216800,
      "temp": 57.13,
      "feels_like": 54.09,
      "pressure": 1003,
      "humidity": 33,
      "dew_point": 26.94,
      "uvi": 5.47,
      "clouds": 5,
      "visibility": 10000,
      "wind_speed": 6.98,
      "wind_deg": 107,
      "wind_gust": 6.96,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711220400,
      "temp": 59.5,
      "feels_like": 56.52,
      "pressure": 1001,
      "humidity": 29,
      "dew_point": 26.17,
      "uvi": 5.48,
      "clouds": 88,
      "visibility": 10000,
      "wind_speed": 7.02,
      "wind_deg": 87,
      "wind_gust": 7.61,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711224000,
      "temp": 61.02,
      "feels_like": 58.08,
      "pressure": 999,
      "humidity": 27,
      "dew_point": 25.95,
      "uvi": 4.63,
      "clouds": 94,
      "visibility": 10000,
      "wind_speed": 7.45,
      "wind_deg": 82,
      "wind_gust": 8.08,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711227600,
      "temp": 61.07,
      "feels_like": 58.1,
      "pressure": 998,
      "humidity": 26,
      "dew_point": 24.85,
      "uvi": 3.23,
      "clouds": 96,
      "visibility": 10000,
      "wind_speed": 6.17,
      "wind_deg": 51,
      "wind_gust": 7.85,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711231200,
      "temp": 60.51,
      "feels_like": 57.52,
      "pressure": 997,
      "humidity": 27,
      "dew_point": 25.36,
      "uvi": 1.87,
      "clouds": 97,
      "visibility": 10000,
      "wind_speed": 5.53,
      "wind_deg": 42,
      "wind_gust": 6.71,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711234800,
      "temp": 58.89,
      "feels_like": 55.89,
      "pressure": 996,
      "humidity": 30,
      "dew_point": 26.82,
      "uvi": 0.8,
      "clouds": 98,
      "visibility": 10000,
      "wind_speed": 1.77,
      "wind_deg": 58,
      "wind_gust": 7.67,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711238400,
      "temp": 58.33,
      "feels_like": 55.47,
      "pressure": 996,
      "humidity": 34,
      "dew_point": 28.58,
      "uvi": 0.27,
      "clouds": 96,
      "visibility": 10000,
      "wind_speed": 1.57,
      "wind_deg": 271,
      "wind_gust": 9.84,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711242000,
      "temp": 52.21,
      "feels_like": 49.21,
      "pressure": 995,
      "humidity": 44,
      "dew_point": 29.61,
      "uvi": 0,
      "clouds": 77,
      "visibility": 10000,
      "wind_speed": 3.29,
      "wind_deg": 108,
      "wind_gust": 4.5,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04d"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711245600,
      "temp": 50.18,
      "feels_like": 47.01,
      "pressure": 996,
      "humidity": 45,
      "dew_point": 28.06,
      "uvi": 0,
      "clouds": 89,
      "visibility": 10000,
      "wind_speed": 5.99,
      "wind_deg": 244,
      "wind_gust": 5.37,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711249200,
      "temp": 47.37,
      "feels_like": 43.45,
      "pressure": 997,
      "humidity": 50,
      "dew_point": 28.36,
      "uvi": 0,
      "clouds": 85,
      "visibility": 10000,
      "wind_speed": 8.28,
      "wind_deg": 263,
      "wind_gust": 7.16,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04n"
        }
      ],
      "pop": 0
    },
    {
      "dt": 1711252800,
      "temp": 46.27,
      "feels_like": 43.59,
      "pressure": 996,
      "humidity": 50,
      "dew_point": 27.27,
      "uvi": 0,
      "clouds": 68,
      "visibility": 10000,
      "wind_speed": 5.39,
      "wind_deg": 251,
      "wind_gust": 4.76,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04n"
        }
      ],
      "pop": 0.08
    },
    {
      "dt": 1711256400,
      "temp": 45.52,
      "feels_like": 42.03,
      "pressure": 995,
      "humidity": 48,
      "dew_point": 25.45,
      "uvi": 0,
      "clouds": 57,
      "visibility": 10000,
      "wind_speed": 6.53,
      "wind_deg": 257,
      "wind_gust": 5.59,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04n"
        }
      ],
      "pop": 0.04
    },
    {
      "dt": 1711260000,
      "temp": 44.56,
      "feels_like": 40.59,
      "pressure": 995,
      "humidity": 47,
      "dew_point": 24.01,
      "uvi": 0,
      "clouds": 49,
      "visibility": 10000,
      "wind_speed": 7.09,
      "wind_deg": 262,
      "wind_gust": 6.04,
      "weather": [
        {
          "id": 802,
          "main": "Clouds",
          "description": "scattered clouds",
          "icon": "03n"
        }
      ],
      "pop": 0.04
    }
  ],
  "daily": [
    {
      "dt": 1711134000,
      "sunrise": 1711112391,
      "sunset": 1711156478,
      "moonrise": 1711148400,
      "moonset": 1711109280,
      "moon_phase": 0.42,
      "temp": {
        "day": 54.43,
        "min": 36.59,
        "max": 58.39,
        "night": 46.51,
        "eve": 50.83,
        "morn": 36.59
      },
      "feels_like": {
        "day": 51.22,
        "night": 43.88,
        "eve": 47.73,
        "morn": 33.58
      },
      "pressure": 1014,
      "humidity": 35,
      "dew_point": 26.4,
      "wind_speed": 9.93,
      "wind_deg": 250,
      "wind_gust": 15.01,
      "weather": [
        {
          "id": 801,
          "main": "Clouds",
          "description": "few clouds",
          "icon": "02d"
        }
      ],
      "clouds": 20,
      "pop": 0.12,
      "uvi": 5.88
    },
    {
      "dt": 1711220400,
      "sunrise": 1711198694,
      "sunset": 1711242938,
      "moonrise": 1711238340,
      "moonset": 1711196940,
      "moon_phase": 0.45,
      "temp": {
        "day": 59.5,
        "min": 40.26,
        "max": 61.07,
        "night": 45.52,
        "eve": 52.21,
        "morn": 40.26
      },
      "feels_like": {
        "day": 56.52,
        "night": 42.03,
        "eve": 49.21,
        "morn": 40.26
      },
      "pressure": 1001,
      "humidity": 29,
      "dew_point": 26.17,
      "wind_speed": 8.7,
      "wind_deg": 128,
      "wind_gust": 10.31,
      "weather": [
        {
          "id": 804,
          "main": "Clouds",
          "description": "overcast clouds",
          "icon": "04d"
        }
      ],
      "clouds": 88,
      "pop": 0.08,
      "uvi": 5.48
    },
    {
      "dt": 1711306800,
      "sunrise": 1711284996,
      "sunset": 1711329398,
      "moonrise": 1711328280,
      "moonset": 1711284540,
      "moon_phase": 0.48,
      "temp": {
        "day": 48.27,
        "min": 26.04,
        "max": 48.27,
        "night": 26.04,
        "eve": 31.41,
        "morn": 40.21
      },
      "feels_like": {
        "day": 44.64,
        "night": 19.51,
        "eve": 22.37,
        "morn": 35.82
      },
      "pressure": 987,
      "humidity": 56,
      "dew_point": 32.25,
      "wind_speed": 11.25,
      "wind_deg": 37,
      "wind_gust": 19.69,
      "weather": [
        {
          "id": 616,
          "main": "Snow",
          "description": "rain and snow",
          "icon": "13d"
        }
      ],
      "clouds": 98,
      "pop": 1,
      "rain": 5.45,
      "snow": 12.63,
      "uvi": 2.27
    },
    {
      "dt": 1711393200,
      "sunrise": 1711371298,
      "sunset": 1711415857,
      "moonrise": 1711418280,
      "moonset": 1711372080,
      "moon_phase": 0.5,
      "temp": {
        "day": 24.39,
        "min": 17.47,
        "max": 31.87,
        "night": 27.27,
        "eve": 31.87,
        "morn": 17.47
      },
      "feels_like": {
        "day": 15.84,
        "night": 23.5,
        "eve": 27.01,
        "morn": 11.71
      },
      "pressure": 1012,
      "humidity": 72,
      "dew_point": 14.68,
      "wind_speed": 7.63,
      "wind_deg": 98,
      "wind_gust": 6.93,
      "weather": [
        {
          "id": 600,
          "main": "Snow",
          "description": "light snow",
          "icon": "13d"
        }
      ],
      "clouds": 100,
      "pop": 0.68,
      "snow": 1.08,
      "uvi": 4.72
    },
    {
      "dt": 1711479600,
      "sunrise": 1711457600,
      "sunset": 1711502317,
      "moonrise": 1711508280,
      "moonset": 1711459680,
      "moon_phase": 0.54,
      "temp": {
        "day": 39,
        "min": 23.05,
        "max": 40.5,
        "night": 32.7,
        "eve": 40.08,
        "morn": 23.05
      },
      "feels_like": {
        "day": 33.8,
        "night": 27.3,
        "eve": 36.25,
        "morn": 18.64
      },
      "pressure": 1008,
      "humidity": 54,
      "dew_point": 22.32,
      "wind_speed": 7.23,
      "wind_deg": 81,
      "wind_gust": 5.64,
      "weather": [
        {
          "id": 616,
          "main": "Snow",
          "description": "rain and snow",
          "icon": "13d"
        }
      ],
      "clouds": 46,
      "pop": 0.4,
      "rain": 0.13,
      "snow": 0.13,
      "uvi": 5
    },
    {
      "dt": 1711566000,
      "sunrise": 1711543903,
      "sunset": 1711588777,
      "moonrise": 1711598460,
      "moonset": 1711547400,
      "moon_phase": 0.58,
      "temp": {
        "day": 46.45,
        "min": 31.21,
        "max": 53.11,
        "night": 39.2,
        "eve": 50.5,
        "morn": 31.75
      },
      "feels_like": {
        "day": 42.57,
        "night": 33.15,
        "eve": 47.32,
        "morn": 24.26
      },
      "pressure": 1008,
      "humidity": 40,
      "dew_point": 22.06,
      "wind_speed": 10.56,
      "wind_deg": 252,
      "wind_gust": 19.04,
      "weather": [
        {
          "id": 803,
          "main": "Clouds",
          "description": "broken clouds",
          "icon": "04d"
        }
      ],
      "clouds": 80,
      "pop": 0.2,
      "uvi": 5
    },
    {
      "dt": 1711652400,
      "sunrise": 1711630205,
      "sunset": 1711675237,
      "moonrise": 1711688760,
      "moonset": 1711635240,
      "moon_phase": 0.61,
      "temp": {
        "day": 51.51,
        "min": 35.85,
        "max": 51.51,
        "night": 39.61,
        "eve": 42.19,
        "morn": 35.85
      },
      "feels_like": {
        "day": 47.73,
        "night": 30.72,
        "eve": 37.44,
        "morn": 30.29
      },
      "pressure": 989,
      "humidity": 29,
      "dew_point": 19.18,
      "wind_speed": 17.11,
      "wind_deg": 290,
      "wind_gust": 35.14,
      "weather": [
        {
          "id": 500,
          "main": "Rain",
          "description": "light rain",
          "icon": "10d"
        }
      ],
      "clouds": 37,
      "pop": 0.84,
      "rain": 0.5,
      "uvi": 5
    },
    {
      "dt": 1711738800,
      "sunrise": 1711716508,
      "sunset": 1711761696,
      "moonrise": 0,
      "moonset": 1711723380,
      "moon_phase": 0.64,
      "temp": {
        "day": 41.95,
        "min": 26.6,
        "max": 45.46,
        "night": 37.33,
        "eve": 45.46,
        "morn": 26.6
      },
      "feels_like": {
        "day": 36.59,
        "night": 37.33,
        "eve": 41.61,
        "morn": 21.81
      },
      "pressure": 1016,
      "humidity": 43,
      "dew_point": 19.36,
      "wind_speed": 8.79,
      "wind_deg": 93,
      "wind_gust": 9.17,
      "weather": [
        {
          "id": 800,
          "main": "Clear",
          "description": "clear sky",
          "icon": "01d"
        }
      ],
      "clouds": 3,
      "pop": 0.16,
      "uvi": 5
    }
  ]
}
"#,
    )
    .unwrap();
}
