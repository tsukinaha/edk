use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsUserplaylist {
    pub params: GetUserUsageStatsUserplaylistParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsUserplaylistParams {
    #[doc = "User Id"]
    #[serde(rename = "user_id")]
    pub user_id: String,
    #[doc = "Number of Days"]
    #[serde(rename = "days")]
    pub days: i32,
    #[doc = "End date of the report in yyyy-MM-dd format"]
    #[serde(rename = "end_date")]
    pub end_date: String,
    #[doc = "Comma separated list of media types to filter (movies,series)"]
    #[serde(rename = "filter")]
    pub filter: String,
}

impl Request for GetUserUsageStatsUserplaylist {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsUserplaylistParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/UserPlaylist";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
