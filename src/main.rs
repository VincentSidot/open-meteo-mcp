use mcp_protocol_sdk::{
    server::McpServer,
    core::{tool::ToolHandler, error::{McpResult, McpError}},
    protocol::types::{Content, CallToolResult},
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use serde_json::Value;

// Open-Meteo API response structures
#[derive(Debug, Deserialize, Serialize)]
struct WeatherResponse {
    latitude: f64,
    longitude: f64,
    hourly: Option<HourlyWeather>,
    current_weather: Option<CurrentWeather>,
}

#[derive(Debug, Deserialize, Serialize)]
struct HourlyWeather {
    time: Vec<String>,
    temperature_2m: Vec<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
struct CurrentWeather {
    temperature: f64,
    windspeed: f64,
    winddirection: f64,
    weathercode: i32,
    time: String,
}

// Tool handler for getting current weather
struct CurrentWeatherHandler;

#[async_trait]
impl ToolHandler for CurrentWeatherHandler {
    async fn call(&self, arguments: HashMap<String, Value>) -> McpResult<CallToolResult> {
        let latitude = arguments.get("latitude")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| McpError::Validation("Missing 'latitude' parameter".to_string()))?;

        let longitude = arguments.get("longitude")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| McpError::Validation("Missing 'longitude' parameter".to_string()))?;

        // Call Open-Meteo API
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
            latitude, longitude
        );

        let client = reqwest::Client::new();
        let response = client.get(&url)
            .send()
            .await
            .map_err(|e| McpError::Internal(format!("Failed to fetch weather data: {}", e)))?;

        if !response.status().is_success() {
            return Err(McpError::Internal(format!(
                "Open-Meteo API error: {}",
                response.status()
            )));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| McpError::Internal(format!("Failed to parse weather data: {}", e)))?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| McpError::Internal(format!("Failed to serialize result: {}", e)))?;

        Ok(CallToolResult {
            content: vec![Content::text(result)],
            is_error: Some(false),
            structured_content: Some(serde_json::to_value(&weather_data)
                .map_err(|e| McpError::Internal(format!("Failed to create structured content: {}", e)))?),
            meta: None,
        })
    }
}

// Tool handler for getting hourly forecast
struct HourlyForecastHandler;

#[async_trait]
impl ToolHandler for HourlyForecastHandler {
    async fn call(&self, arguments: HashMap<String, Value>) -> McpResult<CallToolResult> {
        let latitude = arguments.get("latitude")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| McpError::Validation("Missing 'latitude' parameter".to_string()))?;

        let longitude = arguments.get("longitude")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| McpError::Validation("Missing 'longitude' parameter".to_string()))?;

        let hours = arguments.get("hours")
            .and_then(|v| v.as_u64())
            .unwrap_or(24) as u32; // Default to 24 hours

        // Call Open-Meteo API
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&hourly=temperature_2m&forecast_hours={}",
            latitude, longitude, hours
        );

        let client = reqwest::Client::new();
        let response = client.get(&url)
            .send()
            .await
            .map_err(|e| McpError::Internal(format!("Failed to fetch forecast data: {}", e)))?;

        if !response.status().is_success() {
            return Err(McpError::Internal(format!(
                "Open-Meteo API error: {}",
                response.status()
            )));
        }

        let weather_data: WeatherResponse = response
            .json()
            .await
            .map_err(|e| McpError::Internal(format!("Failed to parse forecast data: {}", e)))?;

        let result = serde_json::to_string_pretty(&weather_data)
            .map_err(|e| McpError::Internal(format!("Failed to serialize result: {}", e)))?;

        Ok(CallToolResult {
            content: vec![Content::text(result)],
            is_error: Some(false),
            structured_content: Some(serde_json::to_value(&weather_data)
                .map_err(|e| McpError::Internal(format!("Failed to create structured content: {}", e)))?),
            meta: None,
        })
    }
}

#[tokio::main]
async fn main() -> McpResult<()> {
    // Create server
    let mut server = McpServer::new("open-meteo-mcp".to_string(), "1.0.0".to_string());

    // Add current weather tool
    server.add_tool(
        "get_current_weather".to_string(),
        Some("Get current weather for a specific location".to_string()),
        serde_json::json!({
            "type": "object",
            "properties": {
                "latitude": {
                    "type": "number",
                    "description": "Latitude in decimal degrees"
                },
                "longitude": {
                    "type": "number",
                    "description": "Longitude in decimal degrees"
                }
            },
            "required": ["latitude", "longitude"]
        }),
        CurrentWeatherHandler,
    ).await?;

    // Add hourly forecast tool
    server.add_tool(
        "get_hourly_forecast".to_string(),
        Some("Get hourly weather forecast for a specific location".to_string()),
        serde_json::json!({
            "type": "object",
            "properties": {
                "latitude": {
                    "type": "number",
                    "description": "Latitude in decimal degrees"
                },
                "longitude": {
                    "type": "number",
                    "description": "Longitude in decimal degrees"
                },
                "hours": {
                    "type": "integer",
                    "description": "Number of hours to forecast (default: 24)",
                    "minimum": 1,
                    "maximum": 168
                }
            },
            "required": ["latitude", "longitude"]
        }),
        HourlyForecastHandler,
    ).await?;

    // Start server with STDIO transport (compatible with Claude Desktop)
    use mcp_protocol_sdk::transport::stdio::StdioServerTransport;
    let transport = StdioServerTransport::new();
    server.start(transport).await?;

    Ok(())
}
