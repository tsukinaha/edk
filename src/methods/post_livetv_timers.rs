use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvTimers {
    pub body: LiveTvTimerInfoDto,
}

impl Request for PostLivetvTimers {
    type Response = ();

    type Body = LiveTvTimerInfoDto;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/Timers";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
