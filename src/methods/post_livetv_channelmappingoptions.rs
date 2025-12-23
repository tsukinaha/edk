use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvChannelmappingoptions {
    pub params: PostLivetvChannelmappingoptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvChannelmappingoptionsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for PostLivetvChannelmappingoptions {
    type Response = ();

    type Body = ();

    type Params = PostLivetvChannelmappingoptionsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/ChannelMappingOptions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
