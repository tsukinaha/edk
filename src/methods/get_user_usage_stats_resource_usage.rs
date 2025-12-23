use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsResourceUsage {
    pub params: GetUserUsageStatsResourceUsageParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsResourceUsageParams {
    #[doc = "Number of Hours"]
    #[serde(rename = "hours")]
    pub hours: i32,
}

impl Request for GetUserUsageStatsResourceUsage {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsResourceUsageParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/resource_usage";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
