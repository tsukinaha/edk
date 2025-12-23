use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadLivetvChannelmappings {
    pub params: HeadLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for HeadLivetvChannelmappings {
    type Response = ();

    type Body = ();

    type Params = HeadLivetvChannelmappingsParams;

    const METHOD: Method = Method::HEAD;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
