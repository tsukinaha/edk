use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteDevices {
    pub params: DeleteDevicesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteDevicesParams {
    #[doc = "Device Id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for DeleteDevices {
    type Response = ();

    type Body = ();

    type Params = DeleteDevicesParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Devices";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
