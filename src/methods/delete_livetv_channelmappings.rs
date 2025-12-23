use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvChannelmappings {
    pub params: DeleteLivetvChannelmappingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvChannelmappingsParams {
    #[doc = "Provider id"]
    #[serde(rename = "ProviderId")]
    pub provider_id: String,
}

impl Request for DeleteLivetvChannelmappings {
    type Response = ();

    type Body = ();

    type Params = DeleteLivetvChannelmappingsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/LiveTv/ChannelMappings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
