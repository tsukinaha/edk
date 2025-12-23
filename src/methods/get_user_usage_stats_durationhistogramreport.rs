use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsDurationhistogramreport {
    pub params: GetUserUsageStatsDurationhistogramreportParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsDurationhistogramreportParams {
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

impl Request for GetUserUsageStatsDurationhistogramreport {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsDurationhistogramreportParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/DurationHistogramReport";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
