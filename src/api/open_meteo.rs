use crate::models::{
    weather::WeatherResponse, 
    geocoding::GeocodingResponse,
    weather_extended::{ExtendedWeatherResponse, AirQualityResponse}
};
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

    pub async fn geocode_city(&self, city: &str, count: u32, country_code: Option<String>) -> Result<GeocodingResponse, ErrorData> {
        let url = if let Some(code) = country_code {
            format!(
                "https://geocoding-api.open-meteo.com/v1/search?name={}&count={}&countryCode={}",
                city, count, code
            )
        } else {
            format!(
                "https://geocoding-api.open-meteo.com/v1/search?name={}&count={}",
                city, count
            )
        };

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

    pub async fn get_extended_weather(
        &self,
        latitude: f64,
        longitude: f64,
        days: u32,
    ) -> Result<ExtendedWeatherResponse, ErrorData> {
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true&hourly=temperature_2m,relativehumidity_2m,apparent_temperature,precipitation,rain,showers,snowfall,weathercode,pressure_msl,surface_pressure,cloudcover,windspeed_10m,winddirection_10m&daily=weathercode,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_sum,windspeed_10m_max&forecast_days={}",
            latitude, longitude, days
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch extended weather data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo API error: {}", response.status()),
                None,
            ));
        }

        let weather_data: ExtendedWeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse extended weather data: {}", e), None))?;

        Ok(weather_data)
    }

    pub async fn get_air_quality(
        &self,
        latitude: f64,
        longitude: f64,
        hours: u32,
    ) -> Result<AirQualityResponse, ErrorData> {
        let url = format!(
            "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={}&longitude={}&hourly=european_aqi,pm10,pm2_5,carbon_monoxide,nitrogen_dioxide,sulphur_dioxide,ozone,aerosol_optical_depth,dust,uv_index,ammonia&forecast_hours={}",
            latitude, longitude, hours
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch air quality data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo Air Quality API error: {}", response.status()),
                None,
            ));
        }

        let air_quality_data: AirQualityResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse air quality data: {}", e), None))?;

        Ok(air_quality_data)
    }

    pub async fn get_weather_history(
        &self,
        latitude: f64,
        longitude: f64,
        start_date: &str,
        end_date: &str,
    ) -> Result<WeatherResponse, ErrorData> {
        let url = format!(
            "https://archive-api.open-meteo.com/v1/archive?latitude={}&longitude={}&start_date={}&end_date={}&hourly=temperature_2m,weathercode,windspeed_10m,winddirection_10m",
            latitude, longitude, start_date, end_date
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch weather history data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(
                format!("Open-Meteo Archive API error: {}", response.status()),
                None,
            ));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse weather history data: {}", e), None))?;

        Ok(weather_data)
    }
}