use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsPlayactivity {
    pub params: GetUserUsageStatsPlayactivityParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsPlayactivityParams {
    #[doc = "Number of Days"]
    #[serde(rename = "days")]
    pub days: i32,
    #[doc = "End date of the report in yyyy-MM-dd format"]
    #[serde(rename = "end_date")]
    pub end_date: String,
    #[doc = "Comma separated list of media types to filter (movies,series)"]
    #[serde(rename = "filter")]
    pub filter: String,
    #[doc = "Data type to return (count,time)"]
    #[serde(rename = "data_type")]
    pub data_type: String,
}

impl Request for GetUserUsageStatsPlayactivity {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsPlayactivityParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/PlayActivity";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
