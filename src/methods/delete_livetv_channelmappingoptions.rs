use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvChannelmappingoptions {
    pub params: DeleteLivetvChannelmappingoptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvChannelmappingoptionsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for DeleteLivetvChannelmappingoptions {
    type Response = ();

    type Body = ();

    type Params = DeleteLivetvChannelmappingoptionsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/LiveTv/ChannelMappingOptions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
