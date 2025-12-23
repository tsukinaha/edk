use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsTvshowsreport {
    pub params: GetUserUsageStatsTvshowsreportParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsTvshowsreportParams {
    #[doc = "Number of Days"]
    #[serde(rename = "days")]
    pub days: i32,
    #[doc = "End date of the report in yyyy-MM-dd format"]
    #[serde(rename = "end_date")]
    pub end_date: String,
}

impl Request for GetUserUsageStatsTvshowsreport {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsTvshowsreportParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/TvShowsReport";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
