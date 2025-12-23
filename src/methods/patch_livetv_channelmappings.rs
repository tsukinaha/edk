use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PatchLivetvChannelmappings {
    pub params: PatchLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PatchLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for PatchLivetvChannelmappings {
    type Response = ();

    type Body = ();

    type Params = PatchLivetvChannelmappingsParams;

    const METHOD: Method = Method::PATCH;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
