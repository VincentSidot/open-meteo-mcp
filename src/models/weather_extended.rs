use serde::{Deserialize, Serialize};
use crate::models::weather::HourlyWeather;

/// Daily weather forecast
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DailyWeather {
    pub time: Vec<String>,
    pub weathercode: Vec<i32>,
    pub temperature_2m_max: Vec<f64>,
    pub temperature_2m_min: Vec<f64>,
    pub sunrise: Vec<String>,
    pub sunset: Vec<String>,
    pub precipitation_sum: Vec<f64>,
    pub windspeed_10m_max: Vec<f64>,
}

/// Detailed current weather conditions
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CurrentWeatherDetails {
    pub temperature: f64,
    pub windspeed: f64,
    pub winddirection: f64,
    pub weathercode: i32,
    pub time: String,
    pub is_day: i32,
    pub temperature_2m: Option<f64>,
    pub relativehumidity_2m: Option<f64>,
    pub apparent_temperature: Option<f64>,
    pub precipitation: Option<f64>,
    pub rain: Option<f64>,
    pub showers: Option<f64>,
    pub snowfall: Option<f64>,
    pub cloudcover: Option<f64>,
    pub pressure_msl: Option<f64>,
    pub surface_pressure: Option<f64>,
}

/// Weather units for API response
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct WeatherUnits {
    pub time: String,
    pub temperature_2m: String,
    pub weathercode: String,
    pub windspeed_10m: String,
    pub winddirection_10m: String,
}

/// Extended weather response with more fields
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ExtendedWeatherResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub generationtime_ms: f64,
    pub utc_offset_seconds: i32,
    pub timezone: String,
    pub timezone_abbreviation: String,
    pub elevation: f64,
    pub current_weather: Option<CurrentWeatherDetails>,
    pub hourly: Option<HourlyWeather>,
    pub hourly_units: Option<WeatherUnits>,
    pub daily: Option<DailyWeather>,
    pub daily_units: Option<WeatherUnits>,
}

/// Air quality data
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AirQuality {
    pub time: Vec<String>,
    pub european_aqi: Vec<Option<i32>>,
    pub pm10: Vec<Option<f64>>,
    pub pm2_5: Vec<Option<f64>>,
    pub carbon_monoxide: Vec<Option<f64>>,
    pub nitrogen_dioxide: Vec<Option<f64>>,
    pub sulphur_dioxide: Vec<Option<f64>>,
    pub ozone: Vec<Option<f64>>,
    pub aerosol_optical_depth: Vec<Option<f64>>,
    pub dust: Vec<Option<f64>>,
    pub uv_index: Vec<Option<f64>>,
    pub ammonia: Vec<Option<f64>>,
}

/// Air quality response
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AirQualityResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub generationtime_ms: f64,
    pub utc_offset_seconds: i32,
    pub timezone: String,
    pub timezone_abbreviation: String,
    pub elevation: f64,
    pub hourly: AirQuality,
}