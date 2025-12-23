use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivestreamsMediainfo {
    pub params: PostLivestreamsMediainfoParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivestreamsMediainfoParams {
    #[doc = "LiveStreamId"]
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: String,
}

impl Request for PostLivestreamsMediainfo {
    type Response = ();

    type Body = ();

    type Params = PostLivestreamsMediainfoParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveStreams/MediaInfo";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
