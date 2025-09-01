// Example of using serde with the weather data structures
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct WeatherDataExample {
    pub location: Location,
    pub current: CurrentConditions,
    pub forecast: Vec<ForecastDay>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Location {
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CurrentConditions {
    pub temperature: f64,
    pub feels_like: f64,
    pub humidity: u32,
    pub wind_speed: f64,
    pub wind_direction: String,
    pub pressure: f64,
    pub visibility: f64,
    pub uv_index: f64,
    pub condition: WeatherCondition,
    pub timestamp: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ForecastDay {
    pub date: String,
    pub max_temp: f64,
    pub min_temp: f64,
    pub avg_humidity: u32,
    pub precipitation: f64,
    pub condition: WeatherCondition,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct WeatherCondition {
    pub text: String,
    pub code: u32,
    pub icon: String,
}

fn main() {
    // Create a sample weather data structure
    let weather_data = WeatherDataExample {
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
                icon: "partly-cloudy.png".to_string(),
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
                    icon: "sunny.png".to_string(),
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
                    icon: "partly-cloudy.png".to_string(),
                },
            },
        ],
    };

    // Serialize to JSON
    let json = serde_json::to_string_pretty(&weather_data).expect("Failed to serialize to JSON");
    println!("Serialized JSON:\n{}", json);

    // Deserialize from JSON
    let deserialized: WeatherDataExample = serde_json::from_str(&json).expect("Failed to deserialize from JSON");
    println!("\nDeserialized data:");
    println!("Location: {}, {}", deserialized.location.name, deserialized.location.country);
    println!("Current temperature: {}°C", deserialized.current.temperature);
    println!("Forecast days: {}", deserialized.forecast.len());
}