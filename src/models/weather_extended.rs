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
    pub is_day: Option<i32>, // Made optional since it might not always be present
    // Removed the extra fields that are not part of current_weather
}

/// Weather units for hourly data
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct HourlyWeatherUnits {
    pub time: String,
    pub temperature_2m: String,
    pub relativehumidity_2m: String,
    pub apparent_temperature: String,
    pub precipitation: String,
    pub rain: String,
    pub showers: String,
    pub snowfall: String,
    pub weathercode: String,
    pub pressure_msl: String,
    pub surface_pressure: String,
    pub cloudcover: String,
    pub windspeed_10m: String,
    pub winddirection_10m: String,
}

/// Weather units for daily data
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DailyWeatherUnits {
    pub time: String,
    pub weathercode: String,
    pub temperature_2m_max: String,
    pub temperature_2m_min: String,
    pub sunrise: String,
    pub sunset: String,
    pub precipitation_sum: String,
    pub windspeed_10m_max: String,
}

/// Weather units for current weather data
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CurrentWeatherUnits {
    pub time: String,
    pub interval: String,
    pub temperature: String,
    pub windspeed: String,
    pub winddirection: String,
    pub is_day: String,
    pub weathercode: String,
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
    pub current_weather_units: Option<CurrentWeatherUnits>,
    pub current_weather: Option<CurrentWeatherDetails>,
    pub hourly: Option<HourlyWeather>,
    pub hourly_units: Option<HourlyWeatherUnits>,
    pub daily: Option<DailyWeather>,
    pub daily_units: Option<DailyWeatherUnits>,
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