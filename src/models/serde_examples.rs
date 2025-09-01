use serde::{Deserialize, Serialize};

/// Example demonstrating serde usage with weather data structures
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

/// Example demonstrating how to use serde with optional fields
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FlexibleWeatherData {
    pub location: String,
    pub temperature: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_speed: Option<f64>,
    #[serde(default)]
    pub is_daytime: bool,
    #[serde(rename = "last_updated")]
    pub last_updated: String,
}

/// Example demonstrating custom serialization with serde
#[derive(Debug, Clone)]
pub struct TemperatureReading {
    pub celsius: f64,
    pub fahrenheit: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Serialize for TemperatureReading {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("TemperatureReading", 3)?;
        state.serialize_field("celsius", &self.celsius)?;
        state.serialize_field("fahrenheit", &self.fahrenheit)?;
        state.serialize_field("timestamp", &self.timestamp.to_rfc3339())?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for TemperatureReading {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, MapAccess, Visitor};
        use std::fmt;

        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "lowercase")]
        enum Field {
            Celsius,
            Fahrenheit,
            Timestamp,
        }

        struct TemperatureReadingVisitor;

        impl<'de> Visitor<'de> for TemperatureReadingVisitor {
            type Value = TemperatureReading;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("struct TemperatureReading")
            }

            fn visit_map<V>(self, mut map: V) -> Result<TemperatureReading, V::Error>
            where
                V: MapAccess<'de>,
            {
                let mut celsius = None;
                let mut fahrenheit = None;
                let mut timestamp = None;
                while let Some(key) = map.next_key()? {
                    match key {
                        Field::Celsius => {
                            if celsius.is_some() {
                                return Err(de::Error::duplicate_field("celsius"));
                            }
                            celsius = Some(map.next_value()?);
                        }
                        Field::Fahrenheit => {
                            if fahrenheit.is_some() {
                                return Err(de::Error::duplicate_field("fahrenheit"));
                            }
                            fahrenheit = Some(map.next_value()?);
                        }
                        Field::Timestamp => {
                            if timestamp.is_some() {
                                return Err(de::Error::duplicate_field("timestamp"));
                            }
                            let ts_str: String = map.next_value()?;
                            timestamp = Some(
                                chrono::DateTime::parse_from_rfc3339(&ts_str)
                                    .map_err(de::Error::custom)?
                                    .with_timezone(&chrono::Utc),
                            );
                        }
                    }
                }
                let celsius = celsius.ok_or_else(|| de::Error::missing_field("celsius"))?;
                let fahrenheit = fahrenheit.ok_or_else(|| de::Error::missing_field("fahrenheit"))?;
                let timestamp = timestamp.ok_or_else(|| de::Error::missing_field("timestamp"))?;
                Ok(TemperatureReading {
                    celsius,
                    fahrenheit,
                    timestamp,
                })
            }
        }

        const FIELDS: &[&str] = &["celsius", "fahrenheit", "timestamp"];
        deserializer.deserialize_struct("TemperatureReading", FIELDS, TemperatureReadingVisitor)
    }
}