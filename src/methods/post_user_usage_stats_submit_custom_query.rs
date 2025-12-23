use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUserUsageStatsSubmitCustomQuery {
    pub body: PlaybackReportingApiCustomQuery,
}

impl Request for PostUserUsageStatsSubmitCustomQuery {
    type Response = ();

    type Body = PlaybackReportingApiCustomQuery;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/user_usage_stats/submit_custom_query";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
