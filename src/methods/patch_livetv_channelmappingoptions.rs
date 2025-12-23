use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PatchLivetvChannelmappingoptions {
    pub params: PatchLivetvChannelmappingoptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PatchLivetvChannelmappingoptionsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for PatchLivetvChannelmappingoptions {
    type Response = ();

    type Body = ();

    type Params = PatchLivetvChannelmappingoptionsParams;

    const METHOD: Method = Method::PATCH;

    const PATH: &'static str = "/LiveTv/ChannelMappingOptions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
