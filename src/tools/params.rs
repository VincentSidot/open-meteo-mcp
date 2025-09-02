use rmcp::schemars;
use serde::Deserialize;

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
    #[schemars(description = "ISO-3166-1 alpha2 country code to filter results (e.g. 'US' for United States, 'DE' for Germany) (optional)")]
    pub country_code: Option<String>,
}