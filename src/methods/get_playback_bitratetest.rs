use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPlaybackBitratetest {
    pub params: GetPlaybackBitratetestParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPlaybackBitratetestParams {
    #[doc = "Size"]
    #[serde(rename = "Size")]
    pub size: i64,
}

impl Request for GetPlaybackBitratetest {
    type Response = ();

    type Body = ();

    type Params = GetPlaybackBitratetestParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Playback/BitrateTest";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
