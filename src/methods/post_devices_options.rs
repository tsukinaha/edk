use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDevicesOptions {
    pub body: DevicesDeviceOptions,
}

impl Request for PostDevicesOptions {
    type Response = ();

    type Body = DevicesDeviceOptions;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Devices/Options";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
