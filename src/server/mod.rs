use rmcp::{
    ServerHandler,
    handler::server::{
        router::tool::ToolRouter,
        wrapper::Parameters,
    },
    model::{ServerCapabilities, ServerInfo, CallToolResult, Content},
    tool, tool_handler, tool_router,
    ErrorData,
};
use serde_json;
use crate::{
    tools::params::{CurrentWeatherParams, HourlyForecastParams, GeocodingParams},
    api::open_meteo::OpenMeteoClient,
};

#[derive(Debug, Clone)]
pub struct WeatherServer {
    tool_router: ToolRouter<Self>,
    api_client: OpenMeteoClient,
}

#[tool_router]
impl WeatherServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
            api_client: OpenMeteoClient::new(),
        }
    }

    #[tool(description = "Get current weather for a specific location")]
    async fn get_current_weather(
        &self,
        Parameters(params): Parameters<CurrentWeatherParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;

        let weather_data = self.api_client.get_current_weather(latitude, longitude).await?;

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

        let weather_data = self.api_client.get_hourly_forecast(latitude, longitude, hours).await?;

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

        let geocoding_data = self.api_client.geocode_city(city, count).await?;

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