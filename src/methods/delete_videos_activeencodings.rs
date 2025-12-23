use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteVideosActiveencodings {
    pub params: DeleteVideosActiveencodingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteVideosActiveencodingsParams {
    #[doc = "The device id of the client requesting. Used to stop encoding processes when needed."]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[doc = "The play session id"]
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: String,
}

impl Request for DeleteVideosActiveencodings {
    type Response = ();

    type Body = ();

    type Params = DeleteVideosActiveencodingsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Videos/ActiveEncodings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
