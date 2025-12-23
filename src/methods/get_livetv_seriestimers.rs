use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvSeriestimers {
    pub params: GetLivetvSeriestimersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvSeriestimersParams {
    #[doc = "Optional. Sort by SortName or Priority"]
    #[serde(rename = "SortBy")]
    pub sort_by: String,
    #[doc = "Optional. Sort in Ascending or Descending order"]
    #[serde(rename = "SortOrder")]
    pub sort_order: String,
}

impl Request for GetLivetvSeriestimers {
    type Response = QueryResultLiveTvSeriesTimerInfoDto;

    type Body = ();

    type Params = GetLivetvSeriestimersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/SeriesTimers";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
