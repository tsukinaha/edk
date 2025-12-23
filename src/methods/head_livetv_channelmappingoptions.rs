use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadLivetvChannelmappingoptions {
    pub params: HeadLivetvChannelmappingoptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadLivetvChannelmappingoptionsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for HeadLivetvChannelmappingoptions {
    type Response = ();

    type Body = ();

    type Params = HeadLivetvChannelmappingoptionsParams;

    const METHOD: Method = Method::HEAD;

    const PATH: &'static str = "/LiveTv/ChannelMappingOptions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
