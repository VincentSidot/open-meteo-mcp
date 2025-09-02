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
use chrono::{Local, Utc};
use crate::{
    tools::params::{CurrentWeatherParams, HourlyForecastParams, GeocodingParams},
    tools::extended_params::{DailyForecastParams, AirQualityParams, WeatherHistoryParams},
    tools::time_params::TimeParams,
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
        // Use a higher default count when a country code is specified to ensure we get results
        let count = match (&params.country_code, params.count) {
            (Some(_), None) => 5, // Default to 5 when country code is specified but no count
            (None, None) => 1,    // Default to 1 when neither country code nor count is specified
            (_, Some(c)) => c.min(10), // Use specified count, max 10
        };
        let country_code = params.country_code.clone();

        let geocoding_data = self.api_client.geocode_city(city, count, country_code).await?;

        let result = serde_json::to_string_pretty(&geocoding_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&geocoding_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }

    #[tool(description = "Get current system time and date to help understand time references like 'tomorrow'")]
    async fn get_current_time(
        &self,
        Parameters(params): Parameters<TimeParams>
    ) -> Result<CallToolResult, ErrorData> {
        let utc = params.utc.unwrap_or(false);
        
        let (current_time, timezone_info) = if utc {
            let now = Utc::now();
            (
                now.to_rfc3339(),
                "UTC".to_string()
            )
        } else {
            let now = Local::now();
            (
                now.to_rfc3339(),
                "Local system timezone".to_string()
            )
        };

        let time_info = serde_json::json!({
            "current_time": current_time,
            "timezone": timezone_info,
            "timestamp": if utc { Utc::now().timestamp() } else { Local::now().timestamp() }
        });

        let result = serde_json::to_string_pretty(&time_info)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(time_info);
        
        Ok(call_result)
    }

    #[tool(description = "Get daily weather forecast for a specific location")]
    async fn get_daily_forecast(
        &self,
        Parameters(params): Parameters<DailyForecastParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;
        let days = params.days.unwrap_or(7); // Default to 7 days

        let weather_data = self.api_client.get_extended_weather(latitude, longitude, days).await?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }

    #[tool(description = "Get air quality data for a specific location")]
    async fn get_air_quality(
        &self,
        Parameters(params): Parameters<AirQualityParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;
        let hours = params.hours.unwrap_or(24); // Default to 24 hours

        let air_quality_data = self.api_client.get_air_quality(latitude, longitude, hours).await?;

        let result = serde_json::to_string_pretty(&air_quality_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&air_quality_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }

    #[tool(description = "Get historical weather data for a specific location and date range")]
    async fn get_weather_history(
        &self,
        Parameters(params): Parameters<WeatherHistoryParams>
    ) -> Result<CallToolResult, ErrorData> {
        let latitude = params.latitude;
        let longitude = params.longitude;
        let start_date = &params.start_date;
        let end_date = &params.end_date;

        let weather_data = self.api_client.get_weather_history(latitude, longitude, start_date, end_date).await?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to serialize result: {}", e), None))?;

        let mut call_result = CallToolResult::success(vec![Content::text(result)]);
        call_result.structured_content = Some(serde_json::to_value(&weather_data)
            .map_err(|e| ErrorData::internal_error(format!("Failed to create structured content: {}", e), None))?);
        
        Ok(call_result)
    }
}

// Implement the server handler
#[tool_handler]
impl ServerHandler for WeatherServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("A weather service that provides current weather and forecasts using the Open-Meteo API. You can also convert city names to GPS coordinates. Use the get_current_time tool to understand time references like 'tomorrow'.".into()),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}