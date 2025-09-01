use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TimeParams {
    #[schemars(description = "If true, returns time in UTC instead of local time")]
    pub utc: Option<bool>,
}