use rmcp::ServiceExt;
use crate::server::WeatherServer;

mod models;
mod tools;
mod api;
mod server;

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
    use crate::models::weather::WeatherResponse;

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