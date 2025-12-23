use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelmappingoptions {
    pub params: GetLivetvChannelmappingoptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelmappingoptionsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for GetLivetvChannelmappingoptions {
    type Response = ();

    type Body = ();

    type Params = GetLivetvChannelmappingoptionsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/ChannelMappingOptions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
