use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct OptionsLivetvChannelmappings {
    pub params: OptionsLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct OptionsLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for OptionsLivetvChannelmappings {
    type Response = ();

    type Body = ();

    type Params = OptionsLivetvChannelmappingsParams;

    const METHOD: Method = Method::OPTIONS;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
