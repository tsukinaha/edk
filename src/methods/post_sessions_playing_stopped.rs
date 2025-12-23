use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsPlayingStopped {
    pub body: PlaybackStopInfo,
}

impl Request for PostSessionsPlayingStopped {
    type Response = ();

    type Body = PlaybackStopInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/Playing/Stopped";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
