use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesCamerauploads {
    pub params: GetDevicesCamerauploadsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDevicesCamerauploadsParams {
    #[doc = "Device Id"]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
}

impl Request for GetDevicesCamerauploads {
    type Response = DevicesContentUploadHistory;

    type Body = ();

    type Params = GetDevicesCamerauploadsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Devices/CameraUploads";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
