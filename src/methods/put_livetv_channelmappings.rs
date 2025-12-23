use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PutLivetvChannelmappings {
    pub body: LiveTvSetChannelMapping,
    pub params: PutLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PutLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for PutLivetvChannelmappings {
    type Response = ();

    type Body = LiveTvSetChannelMapping;

    type Params = PutLivetvChannelmappingsParams;

    const METHOD: Method = Method::PUT;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
