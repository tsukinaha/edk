use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelmappings {
    pub params: GetLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for GetLivetvChannelmappings {
    type Response = ();

    type Body = ();

    type Params = GetLivetvChannelmappingsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
