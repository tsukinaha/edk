use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvSeriestimers {
    pub body: LiveTvSeriesTimerInfoDto,
}

impl Request for PostLivetvSeriestimers {
    type Response = ();

    type Body = LiveTvSeriesTimerInfoDto;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/SeriesTimers";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
