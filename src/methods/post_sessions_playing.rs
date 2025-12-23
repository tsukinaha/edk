use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsPlaying {
    pub body: PlaybackStartInfo,
}

impl Request for PostSessionsPlaying {
    type Response = ();

    type Body = PlaybackStartInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/Playing";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
