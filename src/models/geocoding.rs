use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeocodingResponse {
    pub results: Option<Vec<GeocodingResult>>,
    pub generationtime_ms: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeocodingResult {
    pub id: Option<u64>,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: Option<f64>,
    pub feature_code: Option<String>,
    pub country_code: Option<String>,
    pub admin1_id: Option<u64>,
    pub admin3_id: Option<u64>,
    pub admin4_id: Option<u64>,
    pub timezone: Option<String>,
    pub population: Option<u64>,
    pub postcodes: Option<Vec<String>>,
    pub country_id: Option<u64>,
    pub country: String,
    pub admin1: Option<String>,
    pub admin3: Option<String>,
    pub admin4: Option<String>,
}