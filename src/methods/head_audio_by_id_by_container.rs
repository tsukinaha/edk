use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadAudioByIdByContainer {
    #[doc = "Item Id"]
    pub id: String,
    pub container: String,
    pub params: HeadAudioByIdByContainerParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadAudioByIdByContainerParams {
    #[doc = "The device id of the client requesting. Used to stop encoding processes when needed."]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[doc = "Optional. Specify a starting offset, in ticks. 1 tick = 10000 ms"]
    #[serde(rename = "StartTimeTicks")]
    pub start_time_ticks: Option<i64>,
}

impl Request for HeadAudioByIdByContainer {
    type Response = ();

    type Body = ();

    type Params = HeadAudioByIdByContainerParams;

    const METHOD: Method = Method::HEAD;

    const PATH: &'static str = "/Audio/{Id}/universal.{Container}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Container}", &self.container.to_string_or_empty());

        Cow::Owned(path)
    }
}
