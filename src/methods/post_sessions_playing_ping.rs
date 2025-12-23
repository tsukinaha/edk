use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsPlayingPing {
    pub params: PostSessionsPlayingPingParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsPlayingPingParams {
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: String,
}

impl Request for PostSessionsPlayingPing {
    type Response = ();

    type Body = ();

    type Params = PostSessionsPlayingPingParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/Playing/Ping";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
