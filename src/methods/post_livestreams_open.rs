use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivestreamsOpen {
    pub body: MediaInfoLiveStreamRequest,
}

impl Request for PostLivestreamsOpen {
    type Response = MediaInfoLiveStreamResponse;

    type Body = MediaInfoLiveStreamRequest;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveStreams/Open";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
