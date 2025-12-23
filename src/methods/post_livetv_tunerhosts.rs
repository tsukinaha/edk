use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvTunerhosts {
    pub body: LiveTvTunerHostInfo,
}

impl Request for PostLivetvTunerhosts {
    type Response = LiveTvTunerHostInfo;

    type Body = LiveTvTunerHostInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/TunerHosts";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
