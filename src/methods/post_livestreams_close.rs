use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivestreamsClose {
    pub params: PostLivestreamsCloseParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivestreamsCloseParams {
    #[doc = "LiveStreamId"]
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: String,
}

impl Request for PostLivestreamsClose {
    type Response = ();

    type Body = ();

    type Params = PostLivestreamsCloseParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveStreams/Close";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
