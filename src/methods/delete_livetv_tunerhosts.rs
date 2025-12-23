use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvTunerhosts {
    pub params: DeleteLivetvTunerhostsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvTunerhostsParams {
    #[doc = "Tuner host id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for DeleteLivetvTunerhosts {
    type Response = ();

    type Body = ();

    type Params = DeleteLivetvTunerhostsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/LiveTv/TunerHosts";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
