use crate::models::{weather::WeatherResponse, geocoding::GeocodingResponse};
use rmcp::ErrorData;

#[derive(Debug, Clone)]
pub struct OpenMeteoClient {
    client: reqwest::Client,
}

impl OpenMeteoClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_current_weather(
        &self,
        latitude: f64,
        longitude: f64,
    ) -> Result<WeatherResponse, ErrorData> {
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
            latitude, longitude
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch weather data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo API error: {}", response.status()),
                None,
            ));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse weather data: {}", e), None))?;

        Ok(weather_data)
    }

    pub async fn get_hourly_forecast(
        &self,
        latitude: f64,
        longitude: f64,
        hours: u32,
    ) -> Result<WeatherResponse, ErrorData> {
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&hourly=temperature_2m&forecast_hours={}",
            latitude, longitude, hours
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch forecast data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo API error: {}", response.status()),
                None,
            ));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse forecast data: {}", e), None))?;

        Ok(weather_data)
    }

    pub async fn geocode_city(&self, city: &str, count: u32) -> Result<GeocodingResponse, ErrorData> {
        let url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={}&count={}",
            city, count
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch geocoding data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo Geocoding API error: {}", response.status()),
                None,
            ));
        }

        let geocoding_data: GeocodingResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse geocoding data: {}", e), None))?;

        Ok(geocoding_data)
    }
}