use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvChannelmappings {
    pub body: LiveTvSetChannelMapping,
    pub params: PostLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for PostLivetvChannelmappings {
    type Response = ();

    type Body = LiveTvSetChannelMapping;

    type Params = PostLivetvChannelmappingsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
