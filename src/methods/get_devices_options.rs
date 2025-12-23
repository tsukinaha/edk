use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesOptions {
    pub params: GetDevicesOptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesOptionsParams {
    #[doc = "Device Id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for GetDevicesOptions {
    type Response = DevicesDeviceOptions;

    type Body = ();

    type Params = GetDevicesOptionsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Devices/Options";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
