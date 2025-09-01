#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_weather_data_serialization() {
        let example = WeatherDataExample {
            location: Location {
                name: "New York".to_string(),
                country: "USA".to_string(),
                latitude: 40.7128,
                longitude: -74.0060,
                timezone: "America/New_York".to_string(),
            },
            current: CurrentConditions {
                temperature: 22.5,
                feels_like: 24.0,
                humidity: 65,
                wind_speed: 15.3,
                wind_direction: "SW".to_string(),
                pressure: 1013.25,
                visibility: 10.0,
                uv_index: 5.0,
                condition: WeatherCondition {
                    text: "Partly Cloudy".to_string(),
                    code: 101,
                    icon: "partly-cloudy".to_string(),
                },
                timestamp: "2023-06-15T14:30:00Z".to_string(),
            },
            forecast: vec![
                ForecastDay {
                    date: "2023-06-15".to_string(),
                    max_temp: 25.0,
                    min_temp: 18.0,
                    avg_humidity: 70,
                    precipitation: 0.0,
                    condition: WeatherCondition {
                        text: "Sunny".to_string(),
                        code: 100,
                        icon: "sunny".to_string(),
                    },
                },
                ForecastDay {
                    date: "2023-06-16".to_string(),
                    max_temp: 27.0,
                    min_temp: 20.0,
                    avg_humidity: 65,
                    precipitation: 0.5,
                    condition: WeatherCondition {
                        text: "Partly Cloudy".to_string(),
                        code: 101,
                        icon: "partly-cloudy".to_string(),
                    },
                },
            ],
        };

        // Test serialization
        let json = serde_json::to_string_pretty(&example).unwrap();
        println!("{}", json);

        // Test deserialization
        let deserialized: WeatherDataExample = serde_json::from_str(&json).unwrap();
        assert_eq!(example.location.name, deserialized.location.name);
        assert_eq!(example.current.temperature, deserialized.current.temperature);
        assert_eq!(example.forecast.len(), deserialized.forecast.len());
    }

    #[test]
    fn test_flexible_weather_data() {
        let full_data = FlexibleWeatherData {
            location: "London".to_string(),
            temperature: 18.5,
            humidity: Some(75),
            pressure: Some(1015.0),
            wind_speed: Some(12.0),
            is_daytime: true,
            last_updated: "2023-06-15T14:30:00Z".to_string(),
        };

        let json = serde_json::to_string(&full_data).unwrap();
        let deserialized: FlexibleWeatherData = serde_json::from_str(&json).unwrap();
        assert_eq!(full_data.temperature, deserialized.temperature);
        assert_eq!(full_data.humidity, deserialized.humidity);

        // Test with minimal data
        let minimal_data = FlexibleWeatherData {
            location: "Paris".to_string(),
            temperature: 22.0,
            humidity: None,
            pressure: None,
            wind_speed: None,
            is_daytime: false,
            last_updated: "2023-06-15T14:30:00Z".to_string(),
        };

        let json = serde_json::to_string(&minimal_data).unwrap();
        // Verify that optional fields are not serialized when None
        assert!(!json.contains("humidity"));
        assert!(!json.contains("pressure"));
        assert!(!json.contains("wind_speed"));

        let deserialized: FlexibleWeatherData = serde_json::from_str(&json).unwrap();
        assert_eq!(minimal_data.temperature, deserialized.temperature);
        assert_eq!(minimal_data.humidity, deserialized.humidity);
    }
}