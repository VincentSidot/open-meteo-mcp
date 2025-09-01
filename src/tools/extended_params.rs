use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DailyForecastParams {
    #[schemars(description = "Latitude in decimal degrees")]
    pub latitude: f64,
    #[schemars(description = "Longitude in decimal degrees")]
    pub longitude: f64,
    #[schemars(description = "Number of days to forecast (default: 7)", range(min = 1, max = 14))]
    pub days: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AirQualityParams {
    #[schemars(description = "Latitude in decimal degrees")]
    pub latitude: f64,
    #[schemars(description = "Longitude in decimal degrees")]
    pub longitude: f64,
    #[schemars(description = "Number of hours of air quality data (default: 24)", range(min = 1, max = 168))]
    pub hours: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WeatherHistoryParams {
    #[schemars(description = "Latitude in decimal degrees")]
    pub latitude: f64,
    #[schemars(description = "Longitude in decimal degrees")]
    pub longitude: f64,
    #[schemars(description = "Start date in YYYY-MM-DD format")]
    pub start_date: String,
    #[schemars(description = "End date in YYYY-MM-DD format")]
    pub end_date: String,
}