use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesInfo {
    pub params: GetDevicesInfoParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesInfoParams {
    #[doc = "Device Id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for GetDevicesInfo {
    type Response = DevicesDeviceInfo;

    type Body = ();

    type Params = GetDevicesInfoParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Devices/Info";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
