use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsProcessList {}

impl Request for GetUserUsageStatsProcessList {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/process_list";
}
