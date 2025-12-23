use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvTimers {
    pub params: GetLivetvTimersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvTimersParams {
    #[doc = "Optional filter by channel id."]
    #[serde(rename = "ChannelId")]
    pub channel_id: String,
    #[doc = "Optional filter by timers belonging to a series timer"]
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: String,
}

impl Request for GetLivetvTimers {
    type Response = QueryResultLiveTvTimerInfoDto;

    type Body = ();

    type Params = GetLivetvTimersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Timers";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
