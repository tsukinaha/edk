use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDevicesCamerauploads {
    pub params: PostDevicesCamerauploadsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDevicesCamerauploadsParams {
    #[doc = "Device Id"]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[doc = "Album"]
    #[serde(rename = "Album")]
    pub album: String,
    #[doc = "Name"]
    #[serde(rename = "Name")]
    pub name: String,
    #[doc = "Id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for PostDevicesCamerauploads {
    type Response = ();

    type Body = ();

    type Params = PostDevicesCamerauploadsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Devices/CameraUploads";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
