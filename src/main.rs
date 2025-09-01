use rmcp::{
    ServerHandler,
    handler::server::{
        router::tool::ToolRouter,
        wrapper::Parameters,
    },
    model::{ServerCapabilities, ServerInfo, CallToolResult, Content},
    schemars, tool, tool_handler, tool_router, ServiceExt,
    ErrorData,
};
use serde::{Deserialize, Serialize};

// Open-Meteo API response structures
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct WeatherResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub hourly: Option<HourlyWeather>,
    pub current_weather: Option<CurrentWeather>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct HourlyWeather {
    pub time: Vec<String>,
    pub temperature_2m: Vec<f64>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CurrentWeather {
    pub temperature: f64,
    pub windspeed: f64,
    pub winddirection: f64,
    pub weathercode: i32,
    pub time: String,
}

// Geocoding API response structures
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeocodingResponse {
    pub results: Vec<GeocodingResult>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeocodingResult {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country: String,
    pub admin1: Option<String>,
}

// Tool parameter structures
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CurrentWeatherParams {
    #[schemars(description = "Latitude in decimal degrees")]
    pub latitude: f64,
    #[schemars(description = "Longitude in decimal degrees")]
    pub longitude: f64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct HourlyForecastParams {
    #[schemars(description = "Latitude in decimal degrees")]
    pub latitude: f64,
    #[schemars(description = "Longitude in decimal degrees")]
    pub longitude: f64,
    #[schemars(description = "Number of hours to forecast (default: 24)", range(min = 1, max = 168))]
    pub hours: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GeocodingParams {
    #[schemars(description = "Name of the city to geocode")]
    pub city: String,
    #[schemars(description = "Number of results to return (default: 1, max: 10)", range(min = 1, max = 10))]
    pub count: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct WeatherServer {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl WeatherServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Get current weather for a specific location")]
    async fn get_current_weather(
        &self,
        Parameters(params): Parameters<CurrentWeatherParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;

        // Call Open-Meteo API
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
            latitude, longitude
        );

        let client = reqwest::Client::new();
        let response = client.get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch weather data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(format!(
                "Open-Meteo API error: {}",
                response.status()
            ), None));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse weather data: {}", e), None))?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }

    #[tool(description = "Get hourly weather forecast for a specific location")]
    async fn get_hourly_forecast(
        &self,
        Parameters(params): Parameters<HourlyForecastParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;
        let hours = params.hours.unwrap_or(24); // Default to 24 hours

        // Call Open-Meteo API
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&hourly=temperature_2m&forecast_hours={}",
            latitude, longitude, hours
        );

        let client = reqwest::Client::new();
        let response = client.get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch forecast data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(format!(
                "Open-Meteo API error: {}",
                response.status()
            ), None));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse forecast data: {}", e), None))?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }

    #[tool(description = "Convert city name to GPS coordinates")]
    async fn geocode_city(
        &self,
        Parameters(params): Parameters<GeocodingParams>
    ) -> Result<CallToolResult, ErrorData> {
        let city = &params.city;
        let count = params.count.unwrap_or(1).min(10); // Default to 1, max 10

        // Call Open-Meteo Geocoding API
        let url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={}&count={}",
            city, count
        );

        let client = reqwest::Client::new();
        let response = client.get(&url)
            .send()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to fetch geocoding data: {}", e), None))?;

        if !response.status().is_success() {
            return Err(ErrorData::internal_error(format!(
                "Open-Meteo Geocoding API error: {}",
                response.status()
            ), None));
        }

        let geocoding_data: GeocodingResponse = response
            .json()
            .await
            .map_err(|e| ErrorData::internal_error(format!("Failed to parse geocoding data: {}", e), None))?;

        let result = serde_json::to_string_pretty(&geocoding_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&geocoding_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }
}

// Implement the server handler
#[tool_handler]
impl ServerHandler for WeatherServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("A weather service that provides current weather and forecasts using the Open-Meteo API. You can also convert city names to GPS coordinates.".into()),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create and run the server with STDIO transport
    let service = WeatherServer::new()
        .serve(rmcp::transport::stdio())
        .await
        .inspect_err(|e| {
            eprintln!("Error starting server: {}", e);
        })?;
        
    service.waiting().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weather_response_struct() {
        // Test that we can deserialize a sample weather response
        let sample_response = r#"{
            "latitude": 40.71,
            "longitude": -74.01,
            "current_weather": {
                "temperature": 22.5,
                "windspeed": 15.3,
                "winddirection": 180.0,
                "weathercode": 1,
                "time": "2023-01-01T12:00:00Z"
            },
            "hourly": {
                "time": ["2023-01-01T12:00:00Z", "2023-01-01T13:00:00Z"],
                "temperature_2m": [22.5, 23.1]
            }
        }"#;

        let weather_response: WeatherResponse = serde_json::from_str(sample_response).unwrap();
        
        assert_eq!(weather_response.latitude, 40.71);
        assert_eq!(weather_response.longitude, -74.01);
        assert!(weather_response.current_weather.is_some());
        assert!(weather_response.hourly.is_some());
        
        let current = weather_response.current_weather.unwrap();
        assert_eq!(current.temperature, 22.5);
        assert_eq!(current.windspeed, 15.3);
        
        let hourly = weather_response.hourly.unwrap();
        assert_eq!(hourly.temperature_2m.len(), 2);
        assert_eq!(hourly.temperature_2m[0], 22.5);
        assert_eq!(hourly.temperature_2m[1], 23.1);
    }
}
